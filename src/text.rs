use crate::{Color, Drawing};

/// Common interface for all Vita font types (PGF, PVF, and bitmap).
/// 
/// This is to allow using different font types interchangeably, e.g. for a UI library that
/// wants to support both system fonts and custom bitmap fonts.
pub trait VitaFont {
    /// Draw text at `(x, y)` with the given color and size (in pixels).
    fn draw_text(&self, x: i32, y: i32, color: Color, scale: f32, text: &str, draw: &Drawing);

    /// Draw text with custom line spacing.
    fn draw_text_ls(
        &self,
        x: i32,
        y: i32,
        line_space: f32,
        color: Color,
        scale: f32,
        text: &str,
        draw: &Drawing,
    );

    /// Get the width and height the given text would occupy when rendered
    /// at `size`.
    fn text_dimensions(&self, scale: f32, text: &str) -> (i32, i32);

    /// Get the width the given text would occupy.
    fn text_width(&self, scale: f32, text: &str) -> i32;

    /// Get the height the given text would occupy.
    fn text_height(&self, scale: f32, text: &str) -> i32;
}

impl VitaFont for crate::pgf::Pgf {
    fn draw_text(&self, x: i32, y: i32, color: Color, scale: f32, text: &str, draw: &Drawing) {
        self.draw_text(x, y, color, scale, text, draw);
    }

    fn draw_text_ls(
        &self,
        x: i32,
        y: i32,
        line_space: f32,
        color: Color,
        scale: f32,
        text: &str,
        draw: &Drawing,
    ) {
        self.draw_text_ls(x, y, line_space, color, scale, text, draw);
    }

    fn text_dimensions(&self, scale: f32, text: &str) -> (i32, i32) {
        self.text_dimensions(scale, text)
    }

    fn text_width(&self, scale: f32, text: &str) -> i32 {
        self.text_width(scale, text)
    }

    fn text_height(&self, scale: f32, text: &str) -> i32 {
        self.text_height(scale, text)
    }
}

impl VitaFont for crate::font::Font {
    fn draw_text(&self, x: i32, y: i32, color: Color, scale: f32, text: &str, draw: &Drawing) {
        self.draw_text(x, y, color, scale as u32, text, draw);
    }

    fn draw_text_ls(
        &self,
        x: i32,
        y: i32,
        line_space: f32,
        color: Color,
        scale: f32,
        text: &str,
        draw: &Drawing,
    ) {
        self.draw_text_ls(x, y, line_space, color, scale as u32, text, draw);
    }

    fn text_dimensions(&self, scale: f32, text: &str) -> (i32, i32) {
        self.text_dimensions(scale as u32, text)
    }

    fn text_width(&self, scale: f32, text: &str) -> i32 {
        self.text_width(scale as u32, text)
    }

    fn text_height(&self, scale: f32, text: &str) -> i32 {
        self.text_height(scale as u32, text)
    }
}

impl VitaFont for crate::pvf::Pvf {
    fn draw_text(&self, x: i32, y: i32, color: Color, scale: f32, text: &str, draw: &Drawing) {
        self.draw_text(x, y, color, scale, text, draw);
    }

    fn draw_text_ls(
        &self,
        x: i32,
        y: i32,
        line_space: f32,
        color: Color,
        scale: f32,
        text: &str,
        draw: &Drawing,
    ) {
        self.draw_text_ls(x, y, line_space, color, scale, text, draw);
    }

    fn text_dimensions(&self, scale: f32, text: &str) -> (i32, i32) {
        self.text_dimensions(scale, text)
    }

    fn text_width(&self, scale: f32, text: &str) -> i32 {
        self.text_width(scale, text)
    }

    fn text_height(&self, scale: f32, text: &str) -> i32 {
        self.text_height(scale, text)
    }
}
