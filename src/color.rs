//! A color type matching the RGBA8 / `unsigned int` representation used by
//! vita2d throughout its drawing API.
//!
//! The underlying u32 is stored in the exact format the C library expects:
//! `0xAABBGGRR` (lowest byte = red, highest byte = alpha).  This matches the
//! C macro `RGBA8(r, g, b, a)` from the header.

/// An RGBA color in the format expected by vita2d (`0xAABBGGRR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color(u32);

impl Color {
    /// Construct a new color from individual R, G, B, A components (0-255).
    ///
    /// The resulting u32 layout is `0xAABBGGRR`, which matches vita2d's
    /// `RGBA8(r, g, b, a)` C macro.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color(
            ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32),
        )
    }

    /// Construct from an ABGR u32 (`0xAABBGGRR`), which is vita2d's native
    /// internal representation.
    pub const fn from_raw(raw: u32) -> Self {
        Color(raw)
    }

    /// Return the raw u32 in vita2d's native format.
    pub const fn to_raw(self) -> u32 {
        self.0
    }

    /// Get the red component.
    pub fn r(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    /// Get the green component.
    pub fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    /// Get the blue component.
    pub fn b(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Get the alpha component.
    pub fn a(self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }

    // Convenience constants
    pub const WHITE: Color = Color::rgba(255, 255, 255, 255);
    pub const BLACK: Color = Color::rgba(0, 0, 0, 255);
    pub const RED: Color = Color::rgba(255, 0, 0, 255);
    pub const GREEN: Color = Color::rgba(0, 255, 0, 255);
    pub const BLUE: Color = Color::rgba(0, 0, 255, 255);
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);
}

impl From<Color> for u32 {
    fn from(c: Color) -> u32 {
        c.0
    }
}

impl From<u32> for Color {
    fn from(raw: u32) -> Color {
        Color(raw)
    }
}
