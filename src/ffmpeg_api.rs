use std::{io::Write, process::{Command, Stdio}};

pub struct ExitReturns {
    pub exitcode: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn run(args: Vec<&str>) -> Result<ExitReturns, String> {
    
    match Command::new("ffmpeg").args(args).output() {
        Ok(output) => {
                let exit_code = output.status.code().unwrap_or(1);
                let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
                let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
                Ok(ExitReturns {exitcode: exit_code, stdout: stdout, stderr:  stderr})
        }
        Err(e) => {
            Err(e.to_string())
        }
    }
}

pub fn pipe_io(rgb: &Vec<u8>, width: i32, height: i32, output_pixel_format: &str, encoder: &str, output_path: &str) {

    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-y",
            "-f", "rawvideo",
            "-pixel_format", "rgb24",
            "-video_size", &format!("{width}x{height}"),
            "-i", "pipe:0",
            "-frames:v", "1",
            "-pix_fmt", output_pixel_format,
            "-c:v", encoder,
            output_path,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Failed to start FFmpeg");

    ffmpeg.stdin.take().unwrap().write_all(rgb).expect("Failed to write RGB");

    let status = ffmpeg.wait().unwrap();
    assert!(status.success(), "FFmpeg failed");
}
