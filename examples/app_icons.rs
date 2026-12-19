//! Export the editor lantern at the sizes used by Xcode and the desktop host.
//! Run from the repository root with cargo run --example app_icons.
use image::{Rgba, RgbaImage, imageops::FilterType};
use serde_json::json;
use std::{fs, path::Path};

fn icon(sheet: &RgbaImage, mac: bool) -> RgbaImage {
    // macOS gets a transparent margin. iPadOS supplies its own icon mask.
    let side = if mac { 824.0 } else { 1024.0 };
    let step = if mac { 29 } else { 36 };
    RgbaImage::from_fn(1024, 1024, |x, y| {
        let u = (x as f32 + 0.5 - 512.) / side;
        let v = (y as f32 + 0.5 - 512.) / side;
        let rim = (0.5 - (u.powi(5).abs() + v.powi(5).abs()).powf(0.2)) * side;
        if mac && rim < 0. {
            let shadow = (1. + rim / 32.).max(0.).powi(2);
            return Rgba([0, 0, 0, (shadow * (36. + v * 55.)) as u8]);
        }

        // Same sprite and slate as the editor header, at whole-pixel scale.
        let i = (x as i32 - 512).div_euclid(step) + 10;
        let j = (y as i32 - 512).div_euclid(step) + 12;
        if (0..20).contains(&i) && (0..24).contains(&j) {
            let p = sheet[(i as u32, 64 + j as u32)];
            if p[3] != 0 {
                return p;
            }
        }
        let slate = sheet[(x / 6 % 128, 96 + y / 6 % 128)];
        let d = u.hypot(v - 0.035);
        let glow = (1. - d / 0.54).max(0.).powi(3);
        let lip = if mac {
            (1. - rim / 7.).max(0.) * (22. - v * 38.)
        } else {
            0.
        };
        let channel =
            |i: usize, light: f32| (slate[i] as f32 * (0.83 - v * 0.60) + light * glow + lip) as u8;
        Rgba([channel(0, 408.), channel(1, 150.), channel(2, 21.), 255])
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new("apple/Assets.xcassets/AppIcon.appiconset");
    fs::create_dir_all(dir)?;
    let sheet =
        image::load_from_memory(include_bytes!("../assets/first-light-ui.png"))?.into_rgba8();
    let ios = image::DynamicImage::ImageRgba8(icon(&sheet, false)).into_rgb8();
    ios.save(dir.join("iOS.png"))?;
    let mut images = vec![json!({
        "filename": "iOS.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"
    })];
    let mac = icon(&sheet, true);
    for size in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            let pixels = size * scale;
            let name = format!("Mac-{size}@{scale}x.png");
            image::imageops::resize(&mac, pixels, pixels, FilterType::Lanczos3)
                .save(dir.join(&name))?;
            images.push(json!({
                "filename": name, "idiom": "mac", "scale": format!("{scale}x"),
                "size": format!("{size}x{size}")
            }));
        }
    }
    let contents = json!({"images":images, "info":{"author":"xcode","version":1}});
    fs::write(
        dir.join("Contents.json"),
        serde_json::to_string_pretty(&contents)? + "\n",
    )?;
    Ok(())
}
