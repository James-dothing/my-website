use image::{Rgb, RgbImage};
use noise::{NoiseFn, Perlin};
use std::{path::Path, fs};
#[path = "ffmpeg_api.rs"]
mod ffmpeg_api;

pub fn make() {
    
    let width: u32 = 1920;
    let height: u32 = 1080;
    let perlin = Perlin::new(42);
    let base = [219.0, 226.0, 218.0];
    if Path::new("asset/perlin.png").exists() {
        fs::remove_file("asset/perlin.png").expect("uhhh uhh");
    }
    if Path::new("asset/perlin.webp").exists() {
        fs::remove_file("asset/perlin.webp").expect("uhhh uhh");
    }
    let image = RgbImage::from_fn(width, height, |x, y| {
        let mut value = 0.0;
        let mut amplitude = 0.75;
        let mut frequency = 2.0;
        let mut max_value = 0.0;

        for _ in 0..5 {
            value += perlin.get([
                (x as f64) / 300.0 * frequency,
                (y as f64) / 300.0 * frequency,
            ]) * amplitude;

            max_value += amplitude;

            amplitude *= 0.5;
            frequency *= 1.5;
        }
        let noise = value / max_value;
        let brightness = 1.03 + noise * 0.1;
        //println!("{}", noise);
        let pixel = base.map(|x| {(x * brightness).clamp(0.0, 255.0) as u8});

        Rgb(pixel)
    });

    image.save("asset/perlin.png").unwrap();
//ffmpeg -i asset/perlin.png -c:v libwebp -vf "scale=-2:480:flags=lanczos" asset/perlin.webp
    match ffmpeg_api::run(vec!["-i", "asset/perlin.png", "-c:v", "libwebp", "-vf", "scale=-2:480:flags=lanczos", "asset/perlin.webp"]) {
        Ok(v) => {
            if v.exitcode != 0 {
                panic!("something went wrong! {}", v.stderr);
            }
        },
        Err(e) => {
            panic!("something went wrong! {}", e);
        }
    }
    println!("Generated perlin.webp!");
}
