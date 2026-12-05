//! Reads `tokens.toml` into plain data and rejects anything malformed.

use toml::{Table, Value};

/// Everything `tokens.toml` declares.
#[derive(Debug, PartialEq)]
pub struct Tokens {
    pub colors: Vec<Color>,
    pub groups: Vec<Group>,
    pub contrast: Vec<ContrastRule>,
}

/// A colour with its value in each theme.
#[derive(Debug, PartialEq)]
pub struct Color {
    pub name: String,
    pub light: Rgb,
    pub dark: Rgb,
    pub usage: String,
}

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// A table of single-value tokens, such as `space`.
#[derive(Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub tokens: Vec<Token>,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub name: String,
    pub value: TokenValue,
    pub usage: String,
}

#[derive(Debug, PartialEq)]
pub enum TokenValue {
    Px(u16),
    Ms(u16),
    Int(u16),
    Float(f64),
    Text(String),
}

/// `fg` must reach the contrast ratio `min` on every colour in `on`.
#[derive(Debug, PartialEq)]
pub struct ContrastRule {
    pub fg: String,
    pub on: Vec<String>,
    pub min: f64,
}

pub fn parse(source: &str) -> Result<Tokens, String> {
    let table: Table = source.parse().map_err(|e| format!("tokens.toml: {e}"))?;
    let mut tokens = Tokens {
        colors: Vec::new(),
        groups: Vec::new(),
        contrast: Vec::new(),
    };
    for (key, value) in &table {
        match key.as_str() {
            "color" => tokens.colors = parse_colors(as_table(value, key)?)?,
            "contrast" => tokens.contrast = parse_contrast(value)?,
            _ => tokens.groups.push(parse_group(key, as_table(value, key)?)?),
        }
    }
    check_unique_css_names(&tokens)?;
    Ok(tokens)
}

fn parse_colors(table: &Table) -> Result<Vec<Color>, String> {
    table
        .iter()
        .map(|(name, value)| {
            check_name(name)?;
            let fields = token_fields(name, value, &["light", "dark", "use"])?;
            Ok(Color {
                name: name.clone(),
                light: parse_rgb(name, fields.get("light"))?,
                dark: parse_rgb(name, fields.get("dark"))?,
                usage: usage(name, fields)?,
            })
        })
        .collect()
}

fn parse_group(group: &str, table: &Table) -> Result<Group, String> {
    check_name(group)?;
    let tokens = table
        .iter()
        .map(|(name, value)| parse_token(&format!("{group}.{name}"), name, value))
        .collect::<Result<_, _>>()?;
    Ok(Group {
        name: group.to_owned(),
        tokens,
    })
}

fn parse_token(path: &str, name: &str, value: &Value) -> Result<Token, String> {
    let fields = token_fields(path, value, &["px", "ms", "value", "use"])?;
    check_name(name)?;
    let values: Vec<_> = fields
        .iter()
        .map(|(key, value)| (key.as_str(), value))
        .filter(|(key, _)| *key != "use")
        .collect();
    let value = match values.as_slice() {
        [("px", v)] => TokenValue::Px(parse_u16(path, v)?),
        [("ms", v)] => TokenValue::Ms(parse_u16(path, v)?),
        [("value", Value::String(text))] => TokenValue::Text(clean_text(path, text)?),
        [("value", Value::Float(number))] if number.is_finite() => TokenValue::Float(*number),
        [("value", v)] => TokenValue::Int(parse_u16(path, v)?),
        _ => {
            return Err(format!(
                "{path}: needs exactly one of `px`, `ms` or `value`"
            ));
        }
    };
    Ok(Token {
        name: name.to_owned(),
        value,
        usage: usage(path, fields)?,
    })
}

fn parse_contrast(value: &Value) -> Result<Vec<ContrastRule>, String> {
    let Value::Array(rules) = value else {
        return Err("contrast: must be a list of `[[contrast]]` tables".to_owned());
    };
    rules
        .iter()
        .map(|rule| {
            let fields = token_fields("contrast", rule, &["fg", "on", "min"])?;
            let on = match fields.get("on") {
                Some(Value::Array(names)) => names
                    .iter()
                    .map(|name| name.as_str().map(str::to_owned))
                    .collect::<Option<_>>(),
                _ => None,
            };
            Ok(ContrastRule {
                fg: string_field("contrast", fields, "fg")?,
                on: on.ok_or("contrast: `on` must be a list of colour names")?,
                min: parse_min(fields.get("min"))?,
            })
        })
        .collect()
}

/// Colours become `--acp-<name>` and other tokens `--acp-<group>-<name>`, so
/// a colour such as `space-step-1` would clash with `space.step-1`.
fn check_unique_css_names(tokens: &Tokens) -> Result<(), String> {
    let colors = tokens.colors.iter().map(|color| color.name.clone());
    let others = tokens.groups.iter().flat_map(|group| {
        group
            .tokens
            .iter()
            .map(move |token| format!("{}-{}", group.name, token.name))
    });
    let mut seen = std::collections::HashSet::new();
    match colors.chain(others).find(|name| !seen.insert(name.clone())) {
        Some(name) => Err(format!("`{name}`: two tokens share this CSS name")),
        None => Ok(()),
    }
}

/// The fields of one token, after checking that every key is allowed.
fn token_fields<'a>(path: &str, value: &'a Value, allowed: &[&str]) -> Result<&'a Table, String> {
    let fields = as_table(value, path)?;
    if let Some(key) = fields.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(format!("{path}: unknown key `{key}`"));
    }
    Ok(fields)
}

fn as_table<'a>(value: &'a Value, path: &str) -> Result<&'a Table, String> {
    value
        .as_table()
        .ok_or_else(|| format!("{path}: must be a table"))
}

/// Names become Rust and CSS identifiers, so they are kept to `a-z`, `0-9` and `-`.
fn check_name(name: &str) -> Result<(), String> {
    let starts_with_letter = name.starts_with(|c: char| c.is_ascii_lowercase());
    let well_formed = name.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    });
    if starts_with_letter && well_formed {
        Ok(())
    } else {
        Err(format!(
            "`{name}`: names are lower case words joined by `-`"
        ))
    }
}

fn usage(path: &str, fields: &Table) -> Result<String, String> {
    string_field(path, fields, "use").and_then(|text| clean_text(path, &text))
}

fn string_field(path: &str, fields: &Table, key: &str) -> Result<String, String> {
    fields
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{path}: needs a text `{key}`"))
}

/// Text ends up in comments and string literals, so characters that could
/// close them are refused.
fn clean_text(path: &str, text: &str) -> Result<String, String> {
    let unsafe_char = |c: char| c.is_control() || c == '"' || c == '\\';
    if text.is_empty() || text.contains(unsafe_char) || text.contains("*/") {
        return Err(format!(
            "{path}: text must be one plain line without `\"`, `\\` or `*/`"
        ));
    }
    Ok(text.to_owned())
}

fn parse_u16(path: &str, value: &Value) -> Result<u16, String> {
    value
        .as_integer()
        .and_then(|number| u16::try_from(number).ok())
        .ok_or_else(|| format!("{path}: must be a whole number from 0 to 65535"))
}

/// A contrast ratio runs from 1 (no contrast) to 21 (black on white).
fn parse_min(value: Option<&Value>) -> Result<f64, String> {
    let min = match value {
        Some(Value::Float(number)) => Some(*number),
        Some(Value::Integer(number)) => i32::try_from(*number).ok().map(f64::from),
        _ => None,
    };
    min.filter(|min| (1.0..=21.0).contains(min))
        .ok_or_else(|| "contrast: `min` must be a number from 1 to 21, such as 4.5".to_owned())
}

fn parse_rgb(path: &str, value: Option<&Value>) -> Result<Rgb, String> {
    value
        .and_then(Value::as_str)
        .and_then(parse_hex)
        .ok_or_else(|| format!("{path}: `light` and `dark` must be colours such as \"#1f7a6b\""))
}

fn parse_hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at.checked_add(2)?)?, 16).ok();
    Some(Rgb {
        r: channel(0)?,
        g: channel(2)?,
        b: channel(4)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r##"
        [color]
        bg = { light = "#ffffff", dark = "#000000", use = "Background." }
        text = { light = "#000000", dark = "#ffffff", use = "Text." }

        [space]
        step-1 = { px = 4, use = "Small." }

        [[contrast]]
        fg = "text"
        on = ["bg"]
        min = 4.5
    "##;

    #[test]
    fn parses_every_kind_of_token() {
        let tokens = parse(MINIMAL).unwrap();
        assert_eq!(tokens.colors.len(), 2);
        assert_eq!(tokens.colors[0].dark, Rgb { r: 0, g: 0, b: 0 });
        assert_eq!(tokens.groups[0].tokens[0].value, TokenValue::Px(4));
        assert_eq!(tokens.contrast[0].on, ["bg"]);
    }

    #[test]
    fn reads_values_by_kind() {
        let group = |token: &str| parse(&format!("[g]\nt = {{ {token}, use = \"U.\" }}"));
        let value = |token: &str| {
            group(token)
                .unwrap()
                .groups
                .remove(0)
                .tokens
                .remove(0)
                .value
        };
        assert_eq!(value("ms = 120"), TokenValue::Ms(120));
        assert_eq!(value("value = 400"), TokenValue::Int(400));
        assert_eq!(value("value = 1.5"), TokenValue::Float(1.5));
        assert_eq!(
            value("value = \"Plex\""),
            TokenValue::Text("Plex".to_owned())
        );
        assert!(group("px = -1").is_err());
        assert!(group("px = 1, ms = 1").is_err());
    }

    #[test]
    fn rejects_malformed_tokens() {
        let bad = [
            "[color]\nbg = { light = \"#fff\", dark = \"#000000\", use = \"U.\" }",
            "[color]\nbg = { light = \"#ffffff\", use = \"U.\" }",
            "[color]\nbg = { light = \"#ffffff\", dark = \"#000000\" }",
            "[color]\nbg = { light = \"#ffffff\", dark = \"#000000\", use = \"a */ b\" }",
            "[color]\nBg = { light = \"#ffffff\", dark = \"#000000\", use = \"U.\" }",
            "[g]\nt = { px = 1, use = \"U.\", extra = 1 }",
            "[g]\n2t = { px = 1, use = \"U.\" }",
            "[[contrast]]\nfg = \"text\"\non = [\"bg\"]\nmin = 22",
            "[g]\nt = { value = nan, use = \"U.\" }",
            "[color]\ng-t = { light = \"#ffffff\", dark = \"#000000\", use = \"U.\" }\n[g]\nt = { px = 1, use = \"U.\" }",
        ];
        for source in bad {
            assert!(parse(source).is_err(), "accepted: {source}");
        }
    }

    #[test]
    fn reads_hex_colours() {
        assert_eq!(
            parse_hex("#1f7a6b"),
            Some(Rgb {
                r: 0x1f,
                g: 0x7a,
                b: 0x6b
            })
        );
        assert_eq!(parse_hex("1f7a6b"), None);
        assert_eq!(parse_hex("#1f7a6"), None);
        assert_eq!(parse_hex("#1f7a6g"), None);
        assert_eq!(parse_hex("#1f7aé"), None);
    }
}
