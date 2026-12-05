//! The adkos design tokens: the colours, type, space, sizes and motion that
//! every official adkos interface shares.
//!
//! The values come from `tokens.toml` in this repository, the single source
//! of truth; the web uses the same tokens from `css/tokens.css`. How to use
//! them is in `docs/guide.md`.
//!
//! ```
//! use adkos_design::{DARK, LIGHT, Palette, space, text_size};
//!
//! fn palette(system_is_dark: bool) -> Palette {
//!     if system_is_dark { DARK } else { LIGHT }
//! }
//!
//! let colors = palette(true);
//! assert_ne!(colors.accent, colors.bg);
//! assert_eq!(space::STEP_6, 32);
//! assert!(text_size::XL > text_size::MD);
//! ```

#![no_std]
#![deny(missing_docs)]

mod generated;

pub use generated::*;

/// A colour in sRGB, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Rgb {
    /// A colour from its red, green and blue channels.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}
