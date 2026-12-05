//! The WCAG 2.2 contrast checks declared in `tokens.toml`.

use crate::tokens::{Color, Rgb, Tokens};

/// Fails with every pair, in either theme, that is below its minimum.
pub fn check(tokens: &Tokens) -> Result<(), String> {
    let mut failures = Vec::new();
    for rule in &tokens.contrast {
        for on in &rule.on {
            let (fg, bg) = (find(tokens, &rule.fg), find(tokens, on));
            for (theme, fg, bg) in [("light", fg.light, bg.light), ("dark", fg.dark, bg.dark)] {
                let found = ratio(fg, bg);
                if found < rule.min {
                    failures.push(format!(
                        "{theme}: `{}` on `{on}` has contrast {found:.2}, needs {}",
                        rule.fg, rule.min
                    ));
                }
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// `tokens::parse` has already checked that every name in a rule exists.
fn find<'a>(tokens: &'a Tokens, name: &str) -> &'a Color {
    tokens
        .colors
        .iter()
        .find(|color| color.name == name)
        .unwrap_or_else(|| unreachable!("unknown colour `{name}`"))
}

/// The contrast ratio of two colours, from 1 (the same) to 21 (black on white).
pub fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(color: Rgb) -> f64 {
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// One sRGB channel converted to linear light.
fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::parse;

    const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };
    const WHITE: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };

    #[test]
    fn measures_the_known_extremes() {
        assert!((ratio(BLACK, WHITE) - 21.0).abs() < 1e-9);
        assert!((ratio(WHITE, BLACK) - 21.0).abs() < 1e-9);
        assert!((ratio(WHITE, WHITE) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn matches_a_published_value() {
        // #767676 on white is the classic 4.54:1 grey.
        let grey = Rgb {
            r: 0x76,
            g: 0x76,
            b: 0x76,
        };
        assert!((ratio(grey, WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn reports_a_pair_below_its_minimum_in_each_theme() {
        let tokens = parse(
            r##"
            [color]
            bg = { light = "#ffffff", dark = "#000000", use = "B." }
            fg = { light = "#eeeeee", dark = "#ffffff", use = "F." }
            [[contrast]]
            fg = "fg"
            on = ["bg"]
            min = 4.5
            "##,
        )
        .unwrap();
        let error = check(&tokens).unwrap_err();
        assert!(error.starts_with("light: `fg` on `bg`"), "{error}");
        assert!(!error.contains("dark"), "{error}");
    }
}
