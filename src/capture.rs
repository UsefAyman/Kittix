use super::*;
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    io::Write,
    os::windows::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    thread::JoinHandle,
};
pub fn binary(name: &str) -> Result<Command> {
    let exe = thumb::ffmpeg()
        .context("FFmpeg missing")?
        .with_file_name(name);
    ensure!(exe.is_file(), "Media tool missing");
    let mut cmd = Command::new(exe);
    cmd.creation_flags(0x08000000)
        .args(["-v", "error"])
        .stderr(Stdio::null());
    Ok(cmd)
}
pub fn seconds(ms: i64) -> String {
    format!("{:.3}", ms.max(0) as f64 / 1000.)
}
pub fn destination(ext: &str, smoke: bool) -> Result<PathBuf> {
    let dir = if smoke {
        std::env::current_dir()?
    } else {
        PathBuf::from(std::env::var_os("USERPROFILE").context("Profile unavailable")?)
            .join(if ext == "png" { "Pictures" } else { "Videos" })
            .join("Moonreel")
    };
    fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    Ok(dir.join(format!("Moonreel-{stamp}.{ext}")))
}
fn frame(path: &Path, at: i64, direction: i32) -> Result<i64> {
    let interval = format!("{}%{}", seconds(at - 1200), seconds(at + 1100));
    let out = binary("ffprobe.exe")?
        .args([
            "-protocol_whitelist",
            "file",
            "-read_intervals",
            &interval,
            "-select_streams",
            "v:0",
            "-show_entries",
            "frame=best_effort_timestamp_time",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()?;
    let times: Vec<_> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|s| s.split(',').next()?.parse::<f64>().ok())
        .map(|v| (v * 1000.).round() as i64)
        .collect();
    ensure!(!times.is_empty(), "No frame timestamps");
    let current = times.partition_point(|&t| t <= at + 1).saturating_sub(1);
    Ok(times[current
        .saturating_add_signed(direction as isize)
        .min(times.len() - 1)]
    .max(0))
}
pub fn snapshot(path: &Path, at: i64, to: &Path) -> Result<()> {
    let t = frame(path, at, 0)?;
    let status = binary("ffmpeg.exe")?
        .args([
            "-nostdin",
            "-n",
            "-noautorotate",
            "-ss",
            &seconds(t - 1),
            "-protocol_whitelist",
            "file",
            "-i",
        ])
        .arg(path)
        .args([
            "-map",
            "0:v:0",
            "-frames:v",
            "1",
            "-c:v",
            "png",
            "-update",
            "1",
        ])
        .arg(to)
        .status()?;
    ensure!(
        status.success() && to.metadata()?.len() > 0,
        "Snapshot failed"
    );
    Ok(())
}
fn record(path: &Path, at: i64, to: &Path) -> Result<Child> {
    Ok(binary("ffmpeg.exe")?
        .args([
            "-n",
            "-ss",
            &seconds(at),
            "-readrate",
            "1",
            "-readrate_initial_burst",
            "0.001",
            "-protocol_whitelist",
            "file",
            "-i",
        ])
        .arg(path)
        .args([
            "-map",
            "0:v:0",
            "-map",
            "0:a:0?",
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-preset",
            "ultrafast",
            "-crf",
            "18",
            "-c:a",
            "aac",
            "-movflags",
            "+faststart",
        ])
        .arg(to)
        .stdin(Stdio::piped())
        .spawn()?)
}
#[derive(Default)]
pub struct Capture {
    pub open: bool,
    pub height: i32,
    pub recording: Option<Child>,
    pub stopping: bool,
    pub started: i64,
    shot: Option<JoinHandle<Result<()>>>,
    step: Option<JoinHandle<Result<i64>>>,
    pub cursor: Option<i64>,
}
impl Capture {
    pub fn stop(&mut self) {
        if let Some(c) = &mut self.recording {
            if let Some(mut stdin) = c.stdin.take() {
                let _ = stdin.write_all(b"q\n");
            }
            self.stopping = true;
        }
    }
    pub fn busy(&self) -> bool {
        self.recording.is_some() || self.shot.is_some()
    }
    pub fn reset(&mut self) {
        self.stop();
        self.step = Option::None;
        self.cursor = Option::None;
    }
}
impl App {
    pub fn seek_source(&mut self, t: i64) {
        if self.active {
            self.plus.undo = Some(self.player.time());
            self.plus.dialogue.last = Option::None;
        }
        self.capture.reset();
        self.player.seek(t);
        self.sync_edit_time(t)
    }
    fn sync_edit_time(&mut self, t: i64) {
        if self.editor.open {
            let s = &mut self.editor.seq;
            if let Some(c) = s.clips.get(s.selected) {
                if self.queue.get(self.index) == Some(&c.path) {
                    s.at = s.offset(s.selected) + (t - c.start).clamp(0, c.len());
                }
            }
        }
    }
    pub fn capture_action(&mut self, action: Act) {
        if action == Record && self.capture.recording.is_some() {
            self.capture.stop();
            return;
        }
        if !self.active || !self.player.video() {
            self.note("Open a video first");
            return;
        }
        let path = self.queue[self.index].clone();
        let at = self
            .capture
            .cursor
            .unwrap_or_else(|| self.player.time())
            .max(0);
        let smoke = self.smoke;
        match action {
            Record => {
                if self.player.state() != 3 || self.rate != 0 || self.loop_b.is_some() {
                    self.note("Play at 1x without loop");
                    return;
                }
                match destination("mp4", smoke).and_then(|p| record(&path, at, &p)) {
                    Ok(c) => {
                        self.capture.recording = Some(c);
                        self.capture.stopping = false;
                        self.capture.started = at;
                        self.note("Recording")
                    }
                    Err(_) => self.note("Record failed"),
                }
            }
            UseTool(Tool::Shot) if self.capture.shot.is_none() => {
                self.capture.shot = Some(std::thread::spawn(move || {
                    snapshot(&path, at, &destination("png", smoke)?)
                }));
                self.note("Saving PNG")
            }
            Step | Reverse if self.capture.step.is_none() => {
                self.capture.stop();
                if self.player.state() == 3 {
                    self.player.pause()
                }
                let dir = if action == Reverse { -1 } else { 1 };
                self.capture.step = Some(std::thread::spawn(move || frame(&path, at, dir)));
            }
            _ => {}
        }
    }
    pub fn poll_capture(&mut self) {
        if self.capture.shot.as_ref().is_some_and(|j| j.is_finished()) {
            let ok = matches!(self.capture.shot.take().unwrap().join(), Ok(Ok(())));
            self.note(if ok {
                r"PNG in Pictures\Moonreel"
            } else {
                "Snapshot failed"
            })
        }
        if self.capture.step.as_ref().is_some_and(|j| j.is_finished()) {
            if let Ok(Ok(t)) = self.capture.step.take().unwrap().join() {
                self.player.seek(t);
                self.capture.cursor = Some(t);
                self.sync_edit_time(t);
            } else {
                self.note("Frame unavailable")
            }
        }
        let time = self.player.time();
        if self.player.state() == 3 || self.capture.cursor.is_some_and(|v| (time - v).abs() > 500) {
            self.capture.cursor = Option::None;
        }
        if let Some(c) = &mut self.capture.recording {
            match c.try_wait() {
                Ok(Option::None) => {
                    if !self.active
                        || self.player.state() != 3
                        || self.rate != 0
                        || self.loop_b.is_some()
                    {
                        self.capture.stop()
                    }
                }
                status => {
                    self.capture.recording = Option::None;
                    self.capture.stopping = false;
                    self.note(if matches!(status,Ok(Some(s)) if s.success()) {
                        r"MP4 in Videos\Moonreel"
                    } else {
                        "Recording failed"
                    })
                }
            }
        }
    }
}
#[test]
#[ignore = "requires FFmpeg and a clip"]
fn native_capture() {
    let p = PathBuf::from(std::env::var_os("MOONREEL_TEST_CLIP").unwrap());
    let a = frame(&p, 2000, 0).unwrap();
    let b = frame(&p, a, 1).unwrap();
    assert!(b > a);
    assert_eq!(frame(&p, b, -1).unwrap(), a);
    let png = p.with_file_name(format!("snap-{}.png", std::process::id()));
    snapshot(&p, a, &png).unwrap();
    let data = fs::read(png).unwrap();
    assert_eq!(&data[16..24], &[0, 0, 2, 128, 0, 0, 1, 104]);
    let mp4 = p.with_file_name(format!("record-{}.mp4", std::process::id()));
    let mut c = record(&p, 1000, &mp4).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1600));
    c.stdin.take().unwrap().write_all(b"q\n").unwrap();
    assert!(c.wait().unwrap().success());
    assert!(frame(&mp4, 200, 1).unwrap() > 200);
}
