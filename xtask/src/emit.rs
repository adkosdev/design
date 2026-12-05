//! Writes the tokens as Rust (`src/generated.rs`) and CSS (`css/tokens.css`).

use std::fmt::Write;

use crate::tokens::{Color, Group, Rgb, Token, TokenValue, Tokens};

const HEADER: &str = "Generated from tokens.toml by `cargo xtask gen`. Do not edit.";

/// The prefix of every CSS custom property.
const CSS_PREFIX: &str = "--acp-";

pub fn rust(tokens: &Tokens) -> String {
    let mut out = format!("// {HEADER}\n\nuse crate::Rgb;\n");
    rust_palette(&mut out, &tokens.colors);
    for group in &tokens.groups {
        rust_group(&mut out, group);
    }
    out
}

fn rust_palette(out: &mut String, colors: &[Color]) {
    out.push_str(
        "\n/// Every colour of one theme.\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n\
         pub struct Palette {\n",
    );
    for color in colors {
        let _ = writeln!(
            out,
            "    /// {}\n    pub {}: Rgb,",
            color.usage,
            snake(&color.name)
        );
    }
    out.push_str("}\n");
    let pick_light: fn(&Color) -> Rgb = |color| color.light;
    let pick_dark: fn(&Color) -> Rgb = |color| color.dark;
    for (theme, pick) in [("light", pick_light), ("dark", pick_dark)] {
        let _ = writeln!(
            out,
            "\n/// The {theme} theme.\npub const {}: Palette = Palette {{",
            theme.to_uppercase()
        );
        for color in colors {
            let _ = writeln!(
                out,
                "    {}: {},",
                snake(&color.name),
                rust_rgb(pick(color))
            );
        }
        out.push_str("};\n");
    }
}

fn rust_rgb(color: Rgb) -> String {
    format!(
        "Rgb::new(0x{:02x}, 0x{:02x}, 0x{:02x})",
        color.r, color.g, color.b
    )
}

fn rust_group(out: &mut String, group: &Group) {
    let _ = writeln!(
        out,
        "\n/// The `{}` tokens.\npub mod {} {{",
        group.name,
        snake(&group.name)
    );
    for (index, token) in group.tokens.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let (kind, value, unit) = rust_value(token);
        let _ = writeln!(
            out,
            "    /// {}{unit}\n    pub const {}: {kind} = {value};",
            token.usage,
            snake(&token.name).to_uppercase()
        );
    }
    out.push_str("}\n");
}

/// The Rust type, the literal and a note on the unit for the doc comment.
fn rust_value(token: &Token) -> (&'static str, String, &'static str) {
    match &token.value {
        TokenValue::Px(px) => ("u16", px.to_string(), " In pixels."),
        TokenValue::Ms(ms) => ("u16", ms.to_string(), " In milliseconds."),
        TokenValue::Int(number) => ("u16", number.to_string(), ""),
        TokenValue::Float(number) => ("f32", format!("{number:?}"), ""),
        TokenValue::Text(text) => ("&str", format!("{text:?}"), ""),
    }
}

pub fn css(tokens: &Tokens) -> String {
    let mut out = format!(
        "/* {HEADER} */\n\n\
         /* Colours follow the system theme. To force one, set `color-scheme: light`\n   \
         or `color-scheme: dark` on the root element. */\n\
         :root {{\n  color-scheme: light dark;\n"
    );
    for color in &tokens.colors {
        let value = format!(
            "light-dark({}, {})",
            css_rgb(color.light),
            css_rgb(color.dark)
        );
        css_property(&mut out, &color.usage, &color.name, &value);
    }
    for group in &tokens.groups {
        for token in &group.tokens {
            let name = format!("{}-{}", group.name, token.name);
            css_property(&mut out, &token.usage, &name, &css_value(&token.value));
        }
    }
    out.push_str("}\n");
    out
}

fn css_property(out: &mut String, usage: &str, name: &str, value: &str) {
    let _ = writeln!(out, "\n  /* {usage} */\n  {CSS_PREFIX}{name}: {value};");
}

fn css_rgb(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn css_value(value: &TokenValue) -> String {
    match value {
        TokenValue::Px(px) => format!("{px}px"),
        TokenValue::Ms(ms) => format!("{ms}ms"),
        TokenValue::Int(number) => number.to_string(),
        TokenValue::Float(number) => number.to_string(),
        TokenValue::Text(text) => format!("\"{text}\""),
    }
}

/// `line-height-body` becomes `line_height_body`.
fn snake(name: &str) -> String {
    name.replace('-', "_")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::parse;

    const SOURCE: &str = r##"
        [color]
        accent-soft = { light = "#e8f3f0", dark = "#16322e", use = "Selection." }

        [font]
        family = { value = "IBM Plex Mono", use = "Typeface." }
        line-height = { value = 1.5, use = "Body." }

        [motion]
        fast = { ms = 120, use = "Hover." }
    "##;

    #[test]
    fn writes_rust() {
        let rust = rust(&parse(SOURCE).unwrap());
        assert!(rust.contains("    /// Selection.\n    pub accent_soft: Rgb,\n"));
        assert!(rust.contains(
            "pub const DARK: Palette = Palette {\n    accent_soft: Rgb::new(0x16, 0x32, 0x2e),\n};"
        ));
        assert!(rust.contains(
            "pub mod font {\n    /// Typeface.\n    pub const FAMILY: &str = \"IBM Plex Mono\";\n\n"
        ));
        assert!(rust.contains("    pub const LINE_HEIGHT: f32 = 1.5;\n"));
        assert!(rust.contains("    /// Hover. In milliseconds.\n    pub const FAST: u16 = 120;\n"));
    }

    #[test]
    fn writes_css() {
        let css = css(&parse(SOURCE).unwrap());
        assert!(css.contains("  --acp-accent-soft: light-dark(#e8f3f0, #16322e);\n"));
        assert!(css.contains("  /* Typeface. */\n  --acp-font-family: \"IBM Plex Mono\";\n"));
        assert!(css.contains("  --acp-font-line-height: 1.5;\n"));
        assert!(css.contains("  --acp-motion-fast: 120ms;\n"));
        assert!(css.ends_with("}\n"));
    }
}
