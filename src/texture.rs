//! Safe wrapper around `vita2d_texture`.
//!
//! A [`Texture`] owns a heap-allocated texture on the Vita GPU.  It is not
//! tied to any particular [`Vita2d`](crate::Vita2d) context — the phantom
//! lifetime on the context has been removed because the texture outlives any
//! drawing session and is only freed with `vita2d_free_texture`.

use std::ffi::CString;
use std::marker::PhantomData;

use crate::Drawing;
use crate::Result;
use crate::color::Color;
use crate::enums::TextureFilter;
use crate::enums::TextureFormat;
use crate::error::Vita2dError;

/// A 2D texture / render-target on the Vita GPU.
pub struct Texture {
    pub(crate) raw: *mut vita2d_sys::vita2d_texture,
}

impl Texture {
    // ------------------------------------------------------------------
    // Constructors
    // ------------------------------------------------------------------

    /// Create an empty texture with the default format (RGBA8).
    pub fn empty(width: u32, height: u32) -> Result<Self> {
        let raw = unsafe { vita2d_sys::vita2d_create_empty_texture(width, height) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Create an empty texture with a specific format.
    pub fn empty_with_format(width: u32, height: u32, format: TextureFormat) -> Result<Self> {
        let raw = unsafe {
            vita2d_sys::vita2d_create_empty_texture_format(width, height, format.to_raw())
        };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Create an empty texture that is also a render target.
    pub fn empty_render_target(width: u32, height: u32, format: TextureFormat) -> Result<Self> {
        let raw = unsafe {
            vita2d_sys::vita2d_create_empty_texture_rendertarget(width, height, format.to_raw())
        };
        if raw.is_null() {
            return Err(Vita2dError::RenderTargetCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a PNG file on disk.
    pub fn load_png(path: &str) -> Result<Self> {
        let c_path = CString::new(path)?;
        let raw = unsafe { vita2d_sys::vita2d_load_PNG_file(c_path.as_ptr()) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a PNG in memory.
    pub fn load_png_buffer(data: &[u8]) -> Result<Self> {
        let raw = unsafe { vita2d_sys::vita2d_load_PNG_buffer(data.as_ptr().cast()) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a JPEG file on disk.
    pub fn load_jpeg(path: &str) -> Result<Self> {
        let c_path = CString::new(path)?;
        let raw = unsafe { vita2d_sys::vita2d_load_JPEG_file(c_path.as_ptr()) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a JPEG buffer.
    pub fn load_jpeg_buffer(data: &[u8]) -> Result<Self> {
        let raw = unsafe {
            vita2d_sys::vita2d_load_JPEG_buffer(
                data.as_ptr().cast(),
                data.len() as std::os::raw::c_ulong,
            )
        };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a BMP file on disk.
    pub fn load_bmp(path: &str) -> Result<Self> {
        let c_path = CString::new(path)?;
        let raw = unsafe { vita2d_sys::vita2d_load_BMP_file(c_path.as_ptr()) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    /// Load a texture from a BMP buffer.
    pub fn load_bmp_buffer(data: &[u8]) -> Result<Self> {
        let raw = unsafe { vita2d_sys::vita2d_load_BMP_buffer(data.as_ptr().cast()) };
        if raw.is_null() {
            return Err(Vita2dError::TextureCreationFailed);
        }
        Ok(Self {
            raw,
        })
    }

    // ------------------------------------------------------------------
    // Queries
    // ------------------------------------------------------------------

    pub fn width(&self) -> u32 {
        unsafe { vita2d_sys::vita2d_texture_get_width(self.raw) }
    }

    pub fn height(&self) -> u32 {
        unsafe { vita2d_sys::vita2d_texture_get_height(self.raw) }
    }

    pub fn stride(&self) -> u32 {
        unsafe { vita2d_sys::vita2d_texture_get_stride(self.raw) }
    }

    pub fn format(&self) -> TextureFormat {
        let raw = unsafe { vita2d_sys::vita2d_texture_get_format(self.raw) };
        TextureFormat::from_raw(raw).expect("unknown texture format from vita2d") // Hard crash here, something went very wrong 
    }

    /// Get a pointer to the raw pixel data.  You can write directly to this
    /// buffer to update the texture contents.
    ///
    /// # Safety
    /// The caller must respect the texture's `width`, `height`, `stride`, and
    /// `format` when writing.
    pub unsafe fn data_ptr(&self) -> *mut std::ffi::c_void {
        unsafe { vita2d_sys::vita2d_texture_get_datap(self.raw) }
    }

    /// Get a pointer to the palette data (only valid for paletted formats).
    ///
    /// # Safety
    /// Writing to the palette must follow the format's constraints.
    pub unsafe fn palette_ptr(&self) -> *mut std::ffi::c_void {
        unsafe { vita2d_sys::vita2d_texture_get_palette(self.raw) }
    }

    // ------------------------------------------------------------------
    // Filter configuration
    // ------------------------------------------------------------------

    pub fn min_filter(&self) -> TextureFilter {
        let raw = unsafe { vita2d_sys::vita2d_texture_get_min_filter(self.raw) };
        TextureFilter::from_raw(raw).unwrap_or(TextureFilter::Point)
    }

    pub fn mag_filter(&self) -> TextureFilter {
        let raw = unsafe { vita2d_sys::vita2d_texture_get_mag_filter(self.raw) };
        TextureFilter::from_raw(raw).unwrap_or(TextureFilter::Point)
    }

    pub fn set_filters(&mut self, min_filter: TextureFilter, mag_filter: TextureFilter) {
        unsafe {
            vita2d_sys::vita2d_texture_set_filters(
                self.raw,
                min_filter.to_raw(),
                mag_filter.to_raw(),
            );
        }
    }

    /// Draw this texture at `(x, y)`.
    pub fn draw(&self, x: f32, y: f32, _draw: &Drawing) {
        unsafe { vita2d_sys::vita2d_draw_texture(self.raw, x, y) }
    }

    /// Draw this texture tinted with `color`.
    pub fn draw_tint(&self, x: f32, y: f32, color: Color, _draw: &Drawing) {
        unsafe { vita2d_sys::vita2d_draw_texture_tint(self.raw, x, y, color.to_raw()) }
    }

    /// Draw this texture at `(x, y)`, rotated by `rad` radians.
    pub fn draw_rotate(&self, x: f32, y: f32, rad: f32, _draw: &Drawing) {
        unsafe { vita2d_sys::vita2d_draw_texture_rotate(self.raw, x, y, rad) }
    }

    /// Draw this texture at `(x, y)`, rotated by `rad` radians around a
    /// hotspot `(center_x, center_y)` in local texture space.
    pub fn draw_rotate_hotspot(
        &self,
        x: f32,
        y: f32,
        rad: f32,
        center_x: f32,
        center_y: f32,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_rotate_hotspot(self.raw, x, y, rad, center_x, center_y)
        }
    }

    /// Draw scaled by `(x_scale, y_scale)` at `(x, y)`.
    pub fn draw_scale(&self, x: f32, y: f32, x_scale: f32, y_scale: f32, _draw: &Drawing) {
        unsafe { vita2d_sys::vita2d_draw_texture_scale(self.raw, x, y, x_scale, y_scale) }
    }

    /// Draw a sub-region of the texture.
    pub fn draw_part(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        _draw: &Drawing,
    ) {
        unsafe { vita2d_sys::vita2d_draw_texture_part(self.raw, x, y, tex_x, tex_y, tex_w, tex_h) }
    }

    /// Draw a sub-region scaled.
    pub fn draw_part_scale(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        x_scale: f32,
        y_scale: f32,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_part_scale(
                self.raw, x, y, tex_x, tex_y, tex_w, tex_h, x_scale, y_scale,
            )
        }
    }

    /// Draw with scale, rotation and hotspot.
    pub fn draw_scale_rotate_hotspot(
        &self,
        x: f32,
        y: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        center_x: f32,
        center_y: f32,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_scale_rotate_hotspot(
                self.raw, x, y, x_scale, y_scale, rad, center_x, center_y,
            )
        }
    }

    /// Draw with scale and rotation.
    pub fn draw_scale_rotate(
        &self,
        x: f32,
        y: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_scale_rotate(self.raw, x, y, x_scale, y_scale, rad)
        }
    }

    /// Draw a sub-region with scale and rotation.
    pub fn draw_part_scale_rotate(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_part_scale_rotate(
                self.raw, x, y, tex_x, tex_y, tex_w, tex_h, x_scale, y_scale, rad,
            )
        }
    }

    // --- tinted variants ---

    pub fn draw_tint_rotate(&self, x: f32, y: f32, rad: f32, color: Color, _draw: &Drawing) {
        unsafe { vita2d_sys::vita2d_draw_texture_tint_rotate(self.raw, x, y, rad, color.to_raw()) }
    }

    pub fn draw_tint_rotate_hotspot(
        &self,
        x: f32,
        y: f32,
        rad: f32,
        center_x: f32,
        center_y: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_rotate_hotspot(
                self.raw,
                x,
                y,
                rad,
                center_x,
                center_y,
                color.to_raw(),
            )
        }
    }

    pub fn draw_tint_scale(
        &self,
        x: f32,
        y: f32,
        x_scale: f32,
        y_scale: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_scale(
                self.raw,
                x,
                y,
                x_scale,
                y_scale,
                color.to_raw(),
            )
        }
    }

    pub fn draw_tint_part(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_part(
                self.raw,
                x,
                y,
                tex_x,
                tex_y,
                tex_w,
                tex_h,
                color.to_raw(),
            )
        }
    }

    pub fn draw_tint_part_scale(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        x_scale: f32,
        y_scale: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_part_scale(
                self.raw,
                x,
                y,
                tex_x,
                tex_y,
                tex_w,
                tex_h,
                x_scale,
                y_scale,
                color.to_raw(),
            )
        }
    }

    pub fn draw_tint_scale_rotate_hotspot(
        &self,
        x: f32,
        y: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        center_x: f32,
        center_y: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_scale_rotate_hotspot(
                self.raw,
                x,
                y,
                x_scale,
                y_scale,
                rad,
                center_x,
                center_y,
                color.to_raw(),
            )
        }
    }

    pub fn draw_tint_scale_rotate(
        &self,
        x: f32,
        y: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_tint_scale_rotate(
                self.raw,
                x,
                y,
                x_scale,
                y_scale,
                rad,
                color.to_raw(),
            )
        }
    }

    pub fn draw_part_tint_scale_rotate(
        &self,
        x: f32,
        y: f32,
        tex_x: f32,
        tex_y: f32,
        tex_w: f32,
        tex_h: f32,
        x_scale: f32,
        y_scale: f32,
        rad: f32,
        color: Color,
        _draw: &Drawing,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_texture_part_tint_scale_rotate(
                self.raw,
                x,
                y,
                tex_x,
                tex_y,
                tex_w,
                tex_h,
                x_scale,
                y_scale,
                rad,
                color.to_raw(),
            )
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            vita2d_sys::vita2d_free_texture(self.raw);
        }
    }
}
