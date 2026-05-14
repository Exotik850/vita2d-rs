# vita2d-rs

A safe Rust wrapper around the vita2d library for PlayStation Vita homebrew development.

## Getting Started

Requirements:
- Latest Nightly Rust toolchain with `rustup target add armv7-sony-vita-newlibeabihf`
- The [VitaSDK](https://vitasdk.org/) and its dependencies installed and configured correctly.
- If generating bindings from source (via the `bindgen` feature), you will also need `bindgen` and its dependencies.

After installing the required dependencies, add `vita2d-rs` to your `Cargo.toml`:

```toml
[dependencies]
vita2d-rs = "0.1"
```

Also, while the library provides a default title ID for development convenience, you should set your own unique title ID in `Cargo.toml` for production builds:

```toml
[package.metadata.vita]
title_id = "YOURTITLEID" # 9-char title ID, replace with your own in prod.
```

## Example

```rust
use vita2d_rs::prelude::*;

fn main() {
    // 1. Initialise the library
    let vita = Vita2d::init();
    // Enable V-Sync to avoid screen tearing.
    vita.set_vsync(true);
    println!("vita2d initialised successfully");

    // 2. Load resources (optional)
    let logo = Texture::from_file("assets/vita2d-logo.png").ok();

    // 3. Main loop
    loop {
        // Start drawing a new frame.
        {
            let mut draw = vita.draw_frame();

            // Clear the screen to black.
            draw.set_clear_color(Color::BLACK);
            draw.clear_screen();

            draw.draw_fill_circle(100.0, 160.0, 40.0, Color::RED);

            if let Some(ref logo) = logo {
                logo.draw(200.0, 100.0, &draw);
            }
        }
        vita.swap_buffers();
    }
}
```