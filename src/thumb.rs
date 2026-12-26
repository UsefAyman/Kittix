use std::{
    collections::VecDeque,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread::JoinHandle,
};
pub const W: i32 = 160;
pub const H: i32 = 90;
type Frame = (i64, Vec<u8>);
#[derive(Default)]
pub struct Thumbs {
    cache: VecDeque<Frame>,
    running: Option<JoinHandle<Frame>>,
    last: Option<i64>,
}
pub fn ffmpeg() -> Option<PathBuf> {
    let bin = std::env::current_exe().ok()?.with_file_name("ffmpeg.exe");
    if bin.is_file() {
        return Some(bin);
    }
    let link =
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\WinGet\Links\ffmpeg.exe");
    link.is_file().then_some(link)
}
pub fn decode(path: &Path, second: i64) -> Option<Vec<u8>> {
    let result = Command::new(ffmpeg()?)
        .creation_flags(0x08000000)
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-protocol_whitelist",
            "file",
            "-ss",
            &second.to_string(),
            "-threads",
            "2",
            "-i",
        ])
        .arg(path)
        .args([
            "-map",
            "0:v:0",
            "-frames:v",
            "1",
            "-an",
            "-sn",
            "-vf",
            "scale=160:90:force_original_aspect_ratio=decrease,pad=160:90:(ow-iw)/2:(oh-ih)/2",
            "-pix_fmt",
            "bgra",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    (result.status.success() && result.stdout.len() == (W * H * 4) as usize)
        .then_some(result.stdout)
}
impl Thumbs {
    pub fn poll(&mut self, path: &Path, at: i64) {
        if self.running.as_ref().is_some_and(|h| h.is_finished()) {
            if let Ok(frame) = self.running.take().unwrap().join() {
                self.cache.push_front(frame);
                self.cache.truncate(48)
            }
        }
        if self.last.replace(at) != Some(at)
            || self.running.is_some()
            || self.cache.iter().any(|(s, _)| *s == at)
        {
            return;
        }
        let path = path.to_owned();
        self.running = std::thread::Builder::new()
            .name("moonreel-thumbnail".into())
            .spawn(move || (at, decode(&path, at).unwrap_or_default()))
            .ok();
    }
    pub fn get(&self, at: i64) -> Option<&[u8]> {
        self.cache
            .iter()
            .find(|(s, data)| *s == at && !data.is_empty())
            .map(|(_, v)| v.as_slice())
    }
}
#[test]
#[ignore = "requires a sample clip and local FFmpeg"]
fn preview_pixels() {
    let clip = std::env::var_os("MOONREEL_TEST_CLIP").unwrap();
    let a = decode(Path::new(&clip), 1).unwrap();
    let b = decode(Path::new(&clip), 6).unwrap();
    assert_ne!(a, b);
}
