//! Safe wrapper around `vita2d_font` — a bitmap font loaded from a `.fnt`
//! (AngelCode / BMFont) file.
//!
//! Use [`Font::load_file`] or [`Font::load_memory`] to create a font, and
//! call the `draw_text*` methods to render text.

use std::ffi::CString;

use crate::color::Color;
use crate::error::Vita2dError;
use crate::{Drawing, Result};

/// A bitmap font (AngelCode / BMFont format).
pub struct Font {
    pub(crate) raw: *mut vita2d_sys::vita2d_font,
}

unsafe impl Send for Font {}

impl Font {
    /// Load a font from a `.fnt` file on disk.
    pub fn load_file(path: &str) -> Result<Self> {
        let c_path = CString::new(path)?;
        let raw = unsafe { vita2d_sys::vita2d_load_font_file(c_path.as_ptr()) };
        if raw.is_null() {
            return Err(Vita2dError::FontLoadFailed);
        }
        Ok(Font { raw })
    }

    /// Load a font from a memory buffer.
    pub fn load_memory(data: &[u8]) -> Result<Self> {
        let raw = unsafe {
            vita2d_sys::vita2d_load_font_mem(data.as_ptr().cast(), data.len() as u32)
        };
        if raw.is_null() {
            return Err(Vita2dError::FontLoadFailed);
        }
        Ok(Font { raw })
    }

    /// Draw text at `(x, y)` with the given color and size (in pixels).
    pub fn draw_text(&self, x: i32, y: i32, color: Color, size: u32, text: &str, _draw: &Drawing) {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe {
            vita2d_sys::vita2d_font_draw_text(
                self.raw, x, y, color.to_raw(), size, c_text.as_ptr(),
            );
        }
    }

    /// Draw text with custom line spacing.
    pub fn draw_text_ls(
        &self, x: i32, y: i32, line_space: f32, color: Color, size: u32, text: &str, _draw: &Drawing,
    ) {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe {
            vita2d_sys::vita2d_font_draw_text_ls(
                self.raw, x, y, line_space, color.to_raw(), size, c_text.as_ptr(),
            );
        }
    }

    /// Get the width and height the given text would occupy when rendered
    /// at `size`.
    pub fn text_dimensions(&self, size: u32, text: &str) -> (i32, i32) {
        let c_text = CString::new(text).expect("text contained null byte");
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        unsafe {
            vita2d_sys::vita2d_font_text_dimensions(
                self.raw,
                size,
                c_text.as_ptr(),
                &mut width,
                &mut height,
            );
        }
        (width, height)
    }

    /// Get the width the given text would occupy.
    pub fn text_width(&self, size: u32, text: &str) -> i32 {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe { vita2d_sys::vita2d_font_text_width(self.raw, size, c_text.as_ptr()) }
    }

    /// Get the height the given text would occupy.
    pub fn text_height(&self, size: u32, text: &str) -> i32 {
        let c_text = CString::new(text).expect("text contained null byte");
        unsafe { vita2d_sys::vita2d_font_text_height(self.raw, size, c_text.as_ptr()) }
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            vita2d_sys::vita2d_free_font(self.raw);
        }
    }
}
