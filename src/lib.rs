//! A safe, idiomatic Rust wrapper around the
//! [vita2d](https://github.com/xerpi/vita2dlib) library for the PlayStation
//! Vita.
//!
//! # Architecture
//!
//! * [`Vita2d`] — initialises / finalises the library.  Create **one** for
//!   the lifetime of your application.
//! * [`Drawing`] — a RAII guard returned by [`Vita2d::start_drawing`].
//!   **All drawing operations must happen while a `Drawing` guard is live.**
//!   The guard calls `vita2d_end_drawing` on drop.
//! * [`Texture`](crate::texture::Texture) — a GPU texture (created from
//!   scratch or loaded from PNG/JPEG/BMP).
//! * [`Font`](crate::font::Font), [`Pgf`](crate::pgf::Pgf),
//!   [`Pvf`](crate::pvf::Pvf) — font rendering.
//!
//! # Example
//!
//! ```no_run
//! use vita2d_rs::prelude::*;
//!
//! let vita = Vita2d::init().with_vsync(true);
//!
//! loop {
//!     let mut draw = vita.start_drawing();
//!     draw.clear_screen();
//!     draw.set_clear_color(Color::rgba(30, 30, 30, 255));
//!     draw.draw_rectangle(10.0, 10.0, 100.0, 50.0, Color::RED);
//!     // ... more drawing ...
//! }
//! ```

#![allow(non_upper_case_globals)]

mod color;
pub mod enums;
pub mod error;
mod font;
mod pgf;
mod pvf;
mod text;
pub mod texture;

use std::cell::Cell;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::rc::Rc;

pub use color::Color;
pub use font::Font;
pub use pgf::Pgf;
pub use pvf::Pvf;

use crate::enums::{MemBlockType, MultisampleMode, PrimitiveType, RegionClipMode};
use crate::error::Vita2dError;
use crate::texture::Texture;

/// Shorthand for `Result<T, Vita2dError>`.
pub type Result<T> = std::result::Result<T, Vita2dError>;

/// Prelude — import this for convenient access to everything you need.
pub mod prelude {
    pub use crate::color::Color;
    pub use crate::enums::*;
    pub use crate::error::Vita2dError;
    pub use crate::font::Font;
    pub use crate::pgf::Pgf;
    pub use crate::pvf::Pvf;
    pub use crate::text::VitaFont;
    pub use crate::texture::Texture;
    pub use crate::{Drawing, Result, Vita2d};
}

// ---------------------------------------------------------------------------
// Vita2d — global context (singleton in practice)
// ---------------------------------------------------------------------------

/// The vita2d rendering context.
///
/// Create exactly **one** `Vita2d` instance at the start of your program.  It
/// initialises the hardware and, when dropped, tears everything down cleanly.
///
/// After initialisation, call [`Vita2d::start_drawing`] at the top of each
/// frame to obtain a [`Drawing`] guard.  All drawing calls go through that
/// guard.
///
/// `Vita2d` is `!Send` and `!Sync` — the Vita GPU context is inherently
/// single-threaded.
pub struct Vita2d {
    _not_send_sync: Rc<()>,
}

impl Vita2d {
    /// Initialise vita2d with default settings.
    ///
    /// Returns an error if the low-level `vita2d_init` call fails.
    pub fn init() -> Result<Self> {
        let ret = unsafe { vita2d_sys::vita2d_init() };
        // The C code always returns 1, but check just in case.
        if ret != 1 {
            return Err(Vita2dError::InitFailed(ret));
        }
        Ok(Vita2d {
            _not_send_sync: Rc::new(()),
        })
    }

    /// Initialise with a custom temporary pool size (in bytes).
    pub fn init_advanced(pool_size: u32) -> Result<Self> {
        let ret = unsafe { vita2d_sys::vita2d_init_advanced(pool_size) };
        if ret != 1 {
            return Err(Vita2dError::InitFailed(ret));
        }
        Ok(Vita2d {
            _not_send_sync: Rc::new(()),
        })
    }

    /// Initialise with a custom pool size and MSAA mode.
    pub fn init_advanced_msaa(pool_size: u32, msaa: MultisampleMode) -> Result<Self> {
        let ret = unsafe { vita2d_sys::vita2d_init_advanced_with_msaa(pool_size, msaa.to_raw()) };
        if ret != 1 {
            return Err(Vita2dError::InitFailed(ret));
        }
        Ok(Vita2d {
            _not_send_sync: Rc::new(()),
        })
    }

    /// Enable or disable V-Sync (vertical blank synchronisation).
    pub fn set_vsync(&self, vsync: bool) {
        unsafe { vita2d_sys::vita2d_set_vblank_wait(vsync as i32) }
    }

    /// Builder-style: enable or disable V-Sync.
    pub fn with_vsync(self, vsync: bool) -> Self {
        self.set_vsync(vsync);
        self
    }

    /// Swap the frame buffers and wait for rendering to finish.
    pub fn swap_buffers(&self) {
        unsafe { vita2d_sys::vita2d_swap_buffers() }
    }

    /// Block until rendering is done.
    pub fn wait_rendering_done(&self) {
        unsafe { vita2d_sys::vita2d_wait_rendering_done() }
    }

    /// Update the common dialog state (must be called every frame if you
    /// use system dialogs).
    pub fn common_dialog_update(&self) -> i32 {
        unsafe { vita2d_sys::vita2d_common_dialog_update() }
    }

    /// Begin a new drawing frame.  Returns a [`Drawing`] RAII guard.
    ///
    /// All drawing operations must happen between `start_drawing` and the
    /// drop of the returned guard.
    pub fn start_drawing(&self) -> Drawing<'_> {
        unsafe { vita2d_sys::vita2d_start_drawing() };
        Drawing {
            _ctx: PhantomData,
            clip_depth: Cell::new(0),
        }
    }

    /// Begin drawing to a render-target texture.
    ///
    /// `flags` is a raw `unsigned int` passed directly to
    /// `vita2d_start_drawing_advanced`.
    pub fn start_drawing_advanced<'a>(&'a self, target: &'a Texture, flags: u32) -> Drawing<'a> {
        unsafe {
            vita2d_sys::vita2d_start_drawing_advanced(target.raw, flags);
        }
        Drawing {
            _ctx: PhantomData,
            clip_depth: Cell::new(0),
        }
    }

    // --- Global state getters (available at any time) ---

    /// Get the current clear color.
    pub fn get_clear_color(&self) -> Color {
        let raw = unsafe { vita2d_sys::vita2d_get_clear_color() };
        Color::from_raw(raw)
    }

    /// Get a raw pointer to the current frame-buffer.
    pub fn get_current_fb(&self) -> *mut c_void {
        unsafe { vita2d_sys::vita2d_get_current_fb() }
    }

    /// Get a raw pointer to the GXM context (for advanced use).
    pub fn get_context(&self) -> *mut vita2d_sys::SceGxmContext {
        unsafe { vita2d_sys::vita2d_get_context() }
    }

    /// Get a raw pointer to the shader patcher (for advanced use).
    pub fn get_shader_patcher(&self) -> *mut vita2d_sys::SceGxmShaderPatcher {
        unsafe { vita2d_sys::vita2d_get_shader_patcher() }
    }

    /// Get a pointer to the linear indices used for drawing.
    pub fn get_linear_indices(&self) -> *const u16 {
        unsafe { vita2d_sys::vita2d_get_linear_indices() }
    }

    // --- Memory pool helpers ---

    /// Allocate from the vita2d memory pool.
    ///
    /// # Safety
    /// The caller must not use the allocation after the pool is reset or
    /// vita2d is finalised.
    pub unsafe fn pool_malloc(&self, size: u32) -> *mut c_void {
        unsafe { vita2d_sys::vita2d_pool_malloc(size) }
    }

    /// Allocate aligned memory from the vita2d memory pool.
    ///
    /// # Safety
    /// Same caveats as [`pool_malloc`](Self::pool_malloc).
    pub unsafe fn pool_memalign(&self, size: u32, alignment: u32) -> *mut c_void {
        unsafe { vita2d_sys::vita2d_pool_memalign(size, alignment) }
    }

    /// Get remaining free space in the vita2d memory pool.
    pub fn pool_free_space(&self) -> u32 {
        unsafe { vita2d_sys::vita2d_pool_free_space() }
    }

    /// Reset the vita2d memory pool (invalidates all previous allocations).
    pub fn pool_reset(&self) {
        unsafe { vita2d_sys::vita2d_pool_reset() }
    }

    // --- Texture memory block type ---

    /// Set the memory block type used for new texture allocations.
    pub fn set_texture_alloc_memblock_type(mem_type: MemBlockType) {
        unsafe { vita2d_sys::vita2d_texture_set_alloc_memblock_type(mem_type.to_raw()) }
    }

    /// Get the current memory block type for texture allocations.
    pub fn get_texture_alloc_memblock_type(&self) -> MemBlockType {
        let raw = unsafe { vita2d_sys::vita2d_texture_get_alloc_memblock_type() };
        MemBlockType::from_raw(raw).expect("unknown memblock type")
    }
}

impl Drop for Vita2d {
    fn drop(&mut self) {
        unsafe {
            // Wait for rendering to finish before finalising.
            vita2d_sys::vita2d_wait_rendering_done();
            vita2d_sys::vita2d_fini();
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing — RAII guard that brackets every frame
// ---------------------------------------------------------------------------

/// An active drawing session.
///
/// Created by [`Vita2d::start_drawing`].  **All** drawing methods live on
/// this type.  When the guard goes out of scope, `vita2d_end_drawing` is
/// called automatically.
///
/// The lifetime `'a` ties the guard to the [`Vita2d`] context, preventing
/// the context from being dropped while drawing is in progress.
pub struct Drawing<'a> {
    _ctx: PhantomData<&'a Vita2d>,
    clip_depth: Cell<u32>,
}

impl Drawing<'_> {
    // --- Frame control ---

    /// Clear the screen to the current clear color.
    pub fn clear_screen(&self) {
        unsafe { vita2d_sys::vita2d_clear_screen() }
    }

    /// Set the clear color (used by [`clear_screen`](Self::clear_screen)).
    pub fn set_clear_color(&self, color: Color) {
        unsafe { vita2d_sys::vita2d_set_clear_color(color.to_raw()) }
    }

    // --- Clipping ---

    /// Set the clipping mode and region (hardware-level).
    pub fn set_region_clip(
        &self,
        mode: RegionClipMode,
        x_min: u32,
        y_min: u32,
        x_max: u32,
        y_max: u32,
    ) {
        unsafe { vita2d_sys::vita2d_set_region_clip(mode.to_raw(), x_min, y_min, x_max, y_max) }
    }

    /// Enable scissor-test clipping.
    fn enable_clipping(&self) {
        unsafe { vita2d_sys::vita2d_enable_clipping() }
    }

    /// Disable scissor-test clipping.
    fn disable_clipping(&self) {
        unsafe { vita2d_sys::vita2d_disable_clipping() }
    }

    /// Run a closure with clipping enabled, restoring the previous state.
    ///
    /// Handles nesting correctly — if clipping was already enabled when
    /// `clipped` is called, it stays enabled after the closure returns.
    ///
    /// # Example
    ///
    /// ```
    /// draw.clipped(|draw| {
    ///     draw.set_clip_rectangle(0, 0, 100, 100);
    ///     // everything drawn here is clipped
    /// });
    /// ```
    pub fn clipped(&self, f: impl FnOnce(&Self)) {
        let was_enabled = self.is_clipping_enabled();
        if !was_enabled {
            self.enable_clipping();
        }
        self.clip_depth.update(|d| d + 1);
        f(self);
        self.clip_depth.update(|d| d - 1);
        if !was_enabled {
            self.disable_clipping();
        }
    }

    pub fn clip_depth(&self) -> u32 {
        self.clip_depth.get()
    }

    /// Returns `true` if clipping is currently enabled.
    pub fn is_clipping_enabled(&self) -> bool {
        unsafe { vita2d_sys::vita2d_get_clipping_enabled() != 0 }
    }

    /// Set the clip rectangle (top-left inclusive, bottom-right exclusive).
    pub fn set_clip_rectangle(&self, x_min: i32, y_min: i32, x_max: i32, y_max: i32) {
        unsafe { vita2d_sys::vita2d_set_clip_rectangle(x_min, y_min, x_max, y_max) }
    }

    /// Get the current clip rectangle.
    pub fn get_clip_rectangle(&self) -> (i32, i32, i32, i32) {
        let (mut x_min, mut y_min, mut x_max, mut y_max) = (0, 0, 0, 0);
        unsafe {
            vita2d_sys::vita2d_get_clip_rectangle(&mut x_min, &mut y_min, &mut x_max, &mut y_max);
        }
        (x_min, y_min, x_max, y_max)
    }

    // --- Blend mode ---

    /// Enable or disable additive blending.
    pub fn set_blend_mode_add(&self, enable: bool) {
        unsafe { vita2d_sys::vita2d_set_blend_mode_add(enable as i32) }
    }

    // --- Primitive drawing ---

    /// Draw a single pixel.
    pub fn draw_pixel(&self, x: f32, y: f32, color: Color) {
        unsafe { vita2d_sys::vita2d_draw_pixel(x, y, color.to_raw()) }
    }

    #[cfg(feature = "glam")]
    pub fn draw_pixel_vec(&self, pos: glam::Vec2, color: Color) {
        self.draw_pixel(pos.x, pos.y, color);
    }

    /// Draw a line from `(x0, y0)` to `(x1, y1)`.
    pub fn draw_line(&self, x0: f32, y0: f32, x1: f32, y1: f32, color: Color) {
        unsafe { vita2d_sys::vita2d_draw_line(x0, y0, x1, y1, color.to_raw()) }
    }

    #[cfg(feature = "glam")]
    pub fn draw_line_vec(&self, start: glam::Vec2, end: glam::Vec2, color: Color) {
        self.draw_line(start.x, start.y, end.x, end.y, color);
    }

    /// Draw a filled rectangle with the given top-left corner and
    /// dimensions.
    pub fn draw_rectangle(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        unsafe { vita2d_sys::vita2d_draw_rectangle(x, y, w, h, color.to_raw()) }
    }

    #[cfg(feature = "glam")]
    pub fn draw_rectangle_vec(&self, pos: glam::Vec2, size: glam::Vec2, color: Color) {
        self.draw_rectangle(pos.x, pos.y, size.x, size.y, color);
    }

    /// Draw a filled circle.
    pub fn draw_fill_circle(&self, x: f32, y: f32, radius: f32, color: Color) {
        unsafe { vita2d_sys::vita2d_draw_fill_circle(x, y, radius, color.to_raw()) }
    }

    #[cfg(feature = "glam")]
    pub fn draw_fill_circle_vec(&self, center: glam::Vec2, radius: f32, color: Color) {
        self.draw_fill_circle(center.x, center.y, radius, color);
    }

    /// Draw an array of [`ColorVertex`] vertices using the given primitive
    /// type.  This is the low-level vertex array drawing call for coloured
    /// primitives.
    pub fn draw_array(&self, mode: PrimitiveType, vertices: &[ColorVertex]) {
        unsafe {
            vita2d_sys::vita2d_draw_array(mode.to_raw(), vertices.as_ptr().cast(), vertices.len());
        }
    }

    /// Draw a textured vertex array.
    pub fn draw_textured_array(
        &self,
        texture: &Texture,
        mode: PrimitiveType,
        vertices: &[TextureVertex],
        color: Color,
    ) {
        unsafe {
            vita2d_sys::vita2d_draw_array_textured(
                texture.raw,
                mode.to_raw(),
                vertices.as_ptr().cast(),
                vertices.len(),
                color.to_raw(),
            );
        }
    }
}

impl Drop for Drawing<'_> {
    fn drop(&mut self) {
        unsafe { vita2d_sys::vita2d_end_drawing() }
    }
}

// ---------------------------------------------------------------------------
// Vertex types (repr(C), match the C struct layout exactly)
// ---------------------------------------------------------------------------

/// A coloured vertex matching `vita2d_color_vertex`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub color: Color,
}

impl ColorVertex {
    pub fn new(x: f32, y: f32, z: f32, color: Color) -> Self {
        ColorVertex { x, y, z, color }
    }
}

// Safety: the C struct is 4 × f32, and we keep the same layout.
const _: () = {
    assert!(std::mem::size_of::<ColorVertex>() == 16);
    assert!(std::mem::align_of::<ColorVertex>() == 4);
};

/// A textured vertex matching `vita2d_texture_vertex`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

impl TextureVertex {
    pub fn new(x: f32, y: f32, z: f32, u: f32, v: f32) -> Self {
        TextureVertex { x, y, z, u, v }
    }
}

const _: () = {
    assert!(std::mem::size_of::<TextureVertex>() == 20);
    assert!(std::mem::align_of::<TextureVertex>() == 4);
};

/// A clear vertex matching `vita2d_clear_vertex` (used internally).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClearVertex {
    pub x: f32,
    pub y: f32,
}

impl ClearVertex {
    pub fn new(x: f32, y: f32) -> Self {
        ClearVertex { x, y }
    }
}
