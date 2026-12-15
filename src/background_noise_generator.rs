use image::{Rgb, RgbImage};
use noise::{NoiseFn, Perlin};
use std::process::Command;

pub fn make() {
    let width: u32 = 1920;
    let height: u32 = 1080;
    let perlin = Perlin::new(42);
    let base = [219.0, 226.0, 218.0];
    let image = RgbImage::from_fn(width, height, |x, y| {
        let mut value = 0.0;
        let mut amplitude = 0.75;
        let mut frequency = 0.75;
        let mut max_value = 0.0;

        for _ in 0..5 {
            value += perlin.get([
                x as f64 / 300.0 * frequency,
                y as f64 / 300.0 * frequency,
            ]) * amplitude;

            max_value += amplitude;

            amplitude *= 0.5;
            frequency *= 2.0;
        }
        let noise = value / max_value;
        let brightness = 1.0 + noise * 0.05;
        let pixel = base.map(|x| {(x * brightness).clamp(0.0, 255.0) as u8});

        Rgb(pixel)
    });

    image.save("asset/perlin.png").unwrap();
//ffmpeg -i asset/perlin.png -c:v libwebp -vf "scale=-2:480:flags=lanczos" asset/perlin.webp
    Command::new("ffmpeg").args([
            "-i", "asset/perlin.png", "-c:v", "libwebp", "-vf", "scale=-2:480:flags=lanczos", "asset/perlin.webp"
    ]).output().expect("Failed to execute FFmpeg");
    println!("Generated perlin.webp!");
}
