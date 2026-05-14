//! Safe wrapper around `vita2d_pvf` — the PlayStation Vita's built-in PVF
//! font renderer.
//!
//! PVF fonts can be loaded from the system (default / language-specific) or
//! from a custom `.pvf` file.

use std::ffi::CString;

use crate::color::Color;
use crate::enums::PvfLanguageCode;
use crate::error::Vita2dError;
use crate::{Drawing, Result};

/// Configuration for loading system PVF fonts.
pub struct PvfConfig {
    /// The language code for this font configuration entry.
    pub code: PvfLanguageCode,
    /// Optional callback to determine if a character belongs to this font
    /// group.  `None` means "use the default group for this language".
    pub in_font_group: Option<unsafe extern "C" fn(c: u32) -> i32>,
}

impl PvfConfig {
    /// Create a new config for a given language code with no custom
    /// font-group filter (uses the system default).
    pub fn new(code: PvfLanguageCode) -> Self {
        PvfConfig {
            code,
            in_font_group: None,
        }
    }

    /// Create a config with a custom font-group callback.
    pub fn with_font_group(
        code: PvfLanguageCode,
        in_font_group: unsafe extern "C" fn(c: u32) -> i32,
    ) -> Self {
        PvfConfig {
            code,
            in_font_group: Some(in_font_group),
        }
    }
}

/// A PVF font (PlayStation Vita built-in vector font).
pub struct Pvf {
    pub(crate) raw: *mut vita2d_sys::vita2d_pvf,
}

impl Pvf {
    /// Load the default system PVF font (Latin script).
    pub fn load_default() -> Result<Self> {
        let raw = unsafe { vita2d_sys::vita2d_load_default_pvf() };
        if raw.is_null() {
            return Err(Vita2dError::PvfLoadFailed);
        }
        Ok(Pvf { raw })
    }

    /// Load one or more system PVF fonts using the given configurations.
    ///
    /// This is useful when you need multiple language support (e.g. Japanese
    /// + Latin).
    pub fn load_system(configs: &[PvfConfig]) -> Result<Self> {
        let raw_configs: Vec<vita2d_sys::vita2d_system_pvf_config> = configs
            .iter()
            .map(|c| vita2d_sys::vita2d_system_pvf_config {
                code: c.code.to_raw(),
                in_font_group: c
                    .in_font_group
                    .map(|f| f as unsafe extern "C" fn(u32) -> i32),
            })
            .collect();
        let raw = unsafe {
            vita2d_sys::vita2d_load_system_pvf(
                raw_configs.len() as i32,
                raw_configs.as_ptr(),
            )
        };
        if raw.is_null() {
            return Err(Vita2dError::PvfLoadFailed);
        }
        Ok(Pvf { raw })
    }

    /// Load a custom PVF font from a file.
    pub fn load_custom(path: &str) -> Result<Self> {
        let c_path = CString::new(path)?;
        let raw = unsafe { vita2d_sys::vita2d_load_custom_pvf(c_path.as_ptr()) };
        if raw.is_null() {
            return Err(Vita2dError::PvfLoadFailed);
        }
        Ok(Pvf { raw })
    }

    /// Draw text at `(x, y)` with the given color and scale factor.
    ///
    /// The scale factor determines the size of the rendered text.  A scale
    /// of 1.0 uses the font's default size.
    pub fn draw_text(&self, x: i32, y: i32, color: Color, scale: f32, text: &str, _draw: &Drawing) {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe {
            vita2d_sys::vita2d_pvf_draw_text(
                self.raw, x, y, color.to_raw(), scale, c_text.as_ptr(),
            );
        }
    }

    /// Draw text with custom line spacing.
    pub fn draw_text_ls(
        &self, x: i32, y: i32, line_space: f32, color: Color, scale: f32, text: &str, _draw: &Drawing,
    ) {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe {
            vita2d_sys::vita2d_pvf_draw_text_ls(
                self.raw, x, y, line_space, color.to_raw(), scale, c_text.as_ptr(),
            );
        }
    }

    /// Get the width and height the given text would occupy at the given
    /// scale.
    pub fn text_dimensions(&self, scale: f32, text: &str) -> (i32, i32) {
        let c_text = CString::new(text).expect("text contained null byte");
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        unsafe {
            vita2d_sys::vita2d_pvf_text_dimensions(
                self.raw, scale, c_text.as_ptr(), &mut width, &mut height,
            );
        }
        (width, height)
    }

    /// Get the width the text would occupy.
    pub fn text_width(&self, scale: f32, text: &str) -> i32 {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe { vita2d_sys::vita2d_pvf_text_width(self.raw, scale, c_text.as_ptr()) }
    }

    /// Get the height the text would occupy.
    pub fn text_height(&self, scale: f32, text: &str) -> i32 {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe { vita2d_sys::vita2d_pvf_text_height(self.raw, scale, c_text.as_ptr()) }
    }
}

impl Drop for Pvf {
    fn drop(&mut self) {
        unsafe {
            vita2d_sys::vita2d_free_pvf(self.raw);
        }
    }
}
