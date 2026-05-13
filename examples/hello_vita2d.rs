//! A basic example showcasing the vita2d-rs safe wrapper API.
//!
//! This example demonstrates:
//!
//! * Initialising vita2d with vsync
//! * Loading textures from PNG files
//! * Drawing filled primitives (rectangles, circles, lines, pixels)
//! * Drawing textures with transforms (rotate, scale, tint, sub-region)
//! * Using clipping rectangles
//! * Using additive blending
//! * Loading and drawing system PGF fonts
//! * Render-to-texture
//! * Pool memory queries
//!
//! Build with:
//! ```sh
//! cargo build --example hello_vita2d --target armv7-sony-vita-newlibeabihf
//! ```

use vita2d_rs::prelude::*;

fn main() {
    // 1. Initialise the library
    let vita = Vita2d::init().expect("failed to init vita2d");
    // Enable V-Sync to avoid screen tearing.
    vita.set_vsync(true);
    println!("vita2d initialised successfully");

    // ------------------------------------------------------------------
    // 2. Load textures
    // ------------------------------------------------------------------
    // Textures are loaded from disk into GPU memory.  They are freed
    // automatically when they go out of scope (Drop calls vita2d_free_texture).
    let logo = Texture::load_png("app0:/assets/logo.png").ok();
    let tiles = Texture::load_jpeg("app0:/assets/tiles.jpg").ok();

    // Create an empty render-target texture for off-screen drawing.
    let rt = Texture::empty_render_target(960, 544, TextureFormat::U8U8U8U8Rgba).ok();

    // ------------------------------------------------------------------
    // 3. Load a system font
    // ------------------------------------------------------------------
    let pgf_font = Pgf::load_default().ok();

    // ------------------------------------------------------------------
    // 4. Main loop
    // ------------------------------------------------------------------
    let mut angle: f32 = 0.0;

    loop {
        // Must call common_dialog_update every frame if you use system dialogs.
        vita.common_dialog_update();

        // --- 4a. Render-to-texture pass (optional) ---------------------------
        if let (Some(rt), Some(tiles)) = (&rt, &tiles) {
            let draw = vita.start_drawing_advanced(rt, 0);
            draw.set_clear_color(Color::rgba(0, 0, 0, 255));
            draw.clear_screen();

            // Draw the tiles texture filling the whole render target.
            draw.set_blend_mode_add(false);
            tiles.draw_scale(
                0.0,
                0.0,
                rt.width() as f32 / tiles.width() as f32,
                rt.height() as f32 / tiles.height() as f32,
            );
            // draw goes out of scope → vita2d_end_drawing() called
        }

        // --- 4b. Main screen pass -------------------------------------------
        {
            let draw = vita.start_drawing();

            // Clear to a dark-grey background.
            draw.set_clear_color(Color::rgba(32, 32, 40, 255));
            draw.clear_screen();

            // --- Primitive drawing ---

            // Filled rectangle.
            draw.draw_rectangle(20.0, 20.0, 200.0, 80.0, Color::rgba(0, 128, 255, 200));

            // Filled circle.
            draw.draw_fill_circle(100.0, 160.0, 40.0, Color::RED);

            // Single pixel.
            draw.draw_pixel(200.0, 100.0, Color::WHITE);

            // Line.
            draw.draw_line(20.0, 140.0, 300.0, 140.0, Color::GREEN);

            // --- Texture drawing ---

            // Simple draw at position.
            if let Some(ref logo) = logo {
                logo.draw(400.0, 20.0);
            }

            // Tinted draw — multiplies the texture color with the given color.
            if let Some(ref logo) = logo {
                logo.draw_tint(400.0, 100.0, Color::rgba(255, 128, 128, 255));
            }

            // Rotated draw.
            if let Some(ref logo) = logo {
                angle += 0.01;
                logo.draw_rotate_hotspot(
                    580.0,
                    100.0,
                    angle,
                    logo.width() as f32 / 2.0,
                    logo.height() as f32 / 2.0,
                );
            }

            // Scaled draw.
            if let Some(ref logo) = logo {
                logo.draw_scale(400.0, 170.0, 0.5, 0.5);
            }

            // Sub-region draw — only render the top-left 64×64 pixels.
            if let Some(ref logo) = logo {
                logo.draw_part(400.0, 250.0, 0.0, 0.0, 64.0, 64.0);
            }

            // --- Clipping ---

            // Enable clip rectangle — everything outside this rect is discarded.
            draw.enable_clipping();
            draw.set_clip_rectangle(650, 20, 850, 120);

            // This rectangle will be clipped.
            draw.draw_rectangle(640.0, 10.0, 220.0, 120.0, Color::rgba(255, 255, 0, 128));

            // Draw logo inside the clipped region.
            if let Some(ref logo) = logo {
                logo.draw(660.0, 30.0);
            }

            draw.disable_clipping();

            // --- Additive blending ---

            draw.set_blend_mode_add(true);

            // These shapes will blend additively.
            draw.draw_fill_circle(300.0, 350.0, 50.0, Color::rgba(255, 0, 0, 128));
            draw.draw_fill_circle(340.0, 350.0, 50.0, Color::rgba(0, 255, 0, 128));
            draw.draw_fill_circle(320.0, 390.0, 50.0, Color::rgba(0, 0, 255, 128));

            draw.set_blend_mode_add(false);

            // --- Font drawing ---

            if let Some(ref font) = pgf_font {
                font.draw_text(20, 440, Color::WHITE, 1.0, "Hello from vita2d-rs!");
                font.draw_text(
                    20,
                    470,
                    Color::rgba(255, 200, 64, 255),
                    1.0,
                    "PGF built-in system font",
                );
            }

            // --- Pool info ---
            let free_space = vita.pool_free_space();
            if let Some(ref font) = pgf_font {
                font.draw_text(
                    20,
                    510,
                    Color::rgba(180, 180, 180, 255),
                    0.8,
                    &format!("Pool free: {} bytes", free_space),
                );
            }
        }

        // draw goes out of scope → vita2d_end_drawing() called

        // ------------------------------------------------------------------
        // 5. Present the frame
        // ------------------------------------------------------------------
        vita.swap_buffers();
    }
}
