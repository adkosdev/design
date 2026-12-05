// Generated from tokens.toml by `cargo xtask gen`. Do not edit.

use crate::Rgb;

/// Every colour of one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Palette {
    /// Section labels, the primary action, focus, the cursor and success.
    pub accent: Rgb,
    /// The accent under the pointer.
    pub accent_hover: Rgb,
    /// Selection and pressed controls.
    pub accent_soft: Rgb,
    /// Window and page background.
    pub bg: Rgb,
    /// Errors and destructive actions.
    pub danger: Rgb,
    /// Separators between sections.
    pub line: Rgb,
    /// Control borders.
    pub line_strong: Rgb,
    /// Text on an accent fill.
    pub on_accent: Rgb,
    /// Controls and raised panels.
    pub surface: Rgb,
    /// Text fields, code and the terminal.
    pub surface_sunk: Rgb,
    /// Body text.
    pub text: Rgb,
    /// Disabled text.
    pub text_faint: Rgb,
    /// Secondary text and hints.
    pub text_muted: Rgb,
    /// Warnings and simulation.
    pub warn: Rgb,
}

/// The light theme.
pub const LIGHT: Palette = Palette {
    accent: Rgb::new(0x1f, 0x7a, 0x6b),
    accent_hover: Rgb::new(0x18, 0x64, 0x57),
    accent_soft: Rgb::new(0xe8, 0xf3, 0xf0),
    bg: Rgb::new(0xf3, 0xf5, 0xf7),
    danger: Rgb::new(0xb2, 0x3a, 0x33),
    line: Rgb::new(0xd5, 0xdb, 0xe2),
    line_strong: Rgb::new(0xb4, 0xbd, 0xc8),
    on_accent: Rgb::new(0xff, 0xff, 0xff),
    surface: Rgb::new(0xff, 0xff, 0xff),
    surface_sunk: Rgb::new(0xe8, 0xec, 0xf0),
    text: Rgb::new(0x1a, 0x22, 0x33),
    text_faint: Rgb::new(0x8a, 0x94, 0xa3),
    text_muted: Rgb::new(0x5b, 0x66, 0x77),
    warn: Rgb::new(0x94, 0x5d, 0x0b),
};

/// The dark theme.
pub const DARK: Palette = Palette {
    accent: Rgb::new(0x4d, 0xb6, 0xa2),
    accent_hover: Rgb::new(0x6c, 0xc8, 0xb6),
    accent_soft: Rgb::new(0x16, 0x32, 0x2e),
    bg: Rgb::new(0x10, 0x15, 0x1d),
    danger: Rgb::new(0xee, 0x7a, 0x70),
    line: Rgb::new(0x26, 0x30, 0x40),
    line_strong: Rgb::new(0x3a, 0x46, 0x58),
    on_accent: Rgb::new(0x08, 0x20, 0x1c),
    surface: Rgb::new(0x17, 0x1e, 0x28),
    surface_sunk: Rgb::new(0x0b, 0x0f, 0x15),
    text: Rgb::new(0xe6, 0xeb, 0xf0),
    text_faint: Rgb::new(0x5e, 0x6a, 0x7c),
    text_muted: Rgb::new(0x93, 0xa0, 0xb2),
    warn: Rgb::new(0xe0, 0xa5, 0x48),
};

/// The `font` tokens.
pub mod font {
    /// The only typeface: headings, body, controls and code.
    pub const FAMILY: &str = "IBM Plex Mono";

    /// Line height of body text.
    pub const LINE_HEIGHT_BODY: f32 = 1.55;

    /// Line height of headings.
    pub const LINE_HEIGHT_HEADING: f32 = 1.2;

    /// Headings, labels and buttons.
    pub const WEIGHT_MEDIUM: u16 = 500;

    /// Body text.
    pub const WEIGHT_REGULAR: u16 = 400;
}

/// The `motion` tokens.
pub mod motion {
    /// Hover and press feedback. In milliseconds.
    pub const FAST: u16 = 120;

    /// Panels that open or close. No motion is longer. In milliseconds.
    pub const SLOW: u16 = 320;
}

/// The `size` tokens.
pub mod size {
    /// Width of every border and separator. In pixels.
    pub const BORDER: u16 = 1;

    /// Height of a large control. In pixels.
    pub const CONTROL_LG: u16 = 48;

    /// Height of a control. In pixels.
    pub const CONTROL_MD: u16 = 40;

    /// Height of a small control. In pixels.
    pub const CONTROL_SM: u16 = 32;

    /// Width of the accent ring around the focused control. In pixels.
    pub const FOCUS_RING: u16 = 2;
}

/// The `space` tokens.
pub mod space {
    /// Inside a control, between a mark and its label. In pixels.
    pub const STEP_1: u16 = 4;

    /// Between related items. In pixels.
    pub const STEP_2: u16 = 8;

    /// Between rows of a list. In pixels.
    pub const STEP_3: u16 = 12;

    /// Between groups; page margin on a phone. In pixels.
    pub const STEP_4: u16 = 16;

    /// Between a heading and its content. In pixels.
    pub const STEP_5: u16 = 24;

    /// Between sections; window margin on a desktop. In pixels.
    pub const STEP_6: u16 = 32;

    /// Between large blocks. In pixels.
    pub const STEP_7: u16 = 48;

    /// Between page parts on the web. In pixels.
    pub const STEP_8: u16 = 64;

    /// Around the hero of a web page. In pixels.
    pub const STEP_9: u16 = 96;
}

/// The `text-size` tokens.
pub mod text_size {
    /// Body text on the web. In pixels.
    pub const BASE: u16 = 16;

    /// The largest title, web only. In pixels.
    pub const DISPLAY_LG: u16 = 80;

    /// Larger titles, web only. In pixels.
    pub const DISPLAY_MD: u16 = 56;

    /// Large titles, web only. In pixels.
    pub const DISPLAY_SM: u16 = 40;

    /// Sub-page titles. In pixels.
    pub const LG: u16 = 23;

    /// Section headings. In pixels.
    pub const MD: u16 = 19;

    /// Body text and controls in apps. In pixels.
    pub const SM: u16 = 14;

    /// Screen titles. In pixels.
    pub const XL: u16 = 28;

    /// Section labels and hints. In pixels.
    pub const XS: u16 = 13;
}
