use super::*;
use std::{path::Path, thread::JoinHandle};
#[derive(Clone, Debug)]
pub struct Line {
    pub start: i64,
    pub end: i64,
    pub text: String,
    pub lower: String,
}
pub struct Track {
    pub name: String,
    pub lines: Vec<Line>,
}
#[derive(Default)]
pub struct Dialogue {
    pub tracks: Vec<Track>,
    pub job: Option<JoinHandle<Vec<Track>>>,
    pub scanned: bool,
    pub primary: usize,
    pub secondary: Option<usize>,
    pub native: Option<i32>,
    pub auto: bool,
    pub last: Option<usize>,
    pub replay: Option<(i64, i32)>,
    pub pending: Option<Feature>,
    pub query: String,
}
impl Dialogue {
    pub fn lines(&self) -> &[Line] {
        self.tracks
            .get(self.primary)
            .map_or(&[], |t| t.lines.as_slice())
    }
    pub fn index(&self, t: i64) -> Option<usize> {
        self.lines()
            .partition_point(|l| l.start <= t)
            .checked_sub(1)
    }
    pub fn current(&self, t: i64) -> Option<&Line> {
        self.index(t)
            .map(|i| &self.lines()[i])
            .filter(|l| l.end > t)
    }
    pub fn scan(&mut self, path: PathBuf, external: Option<PathBuf>) {
        if self.scanned {
            return;
        }
        self.scanned = true;
        self.job = Some(std::thread::spawn(move || scan(&path, external)));
    }
}
fn timestamp(t: &str) -> Option<i64> {
    let mut parts = t.trim().split([':', ',', '.']).map(str::parse::<i64>);
    let h = parts.next()?.ok()?;
    let m = parts.next()?.ok()?;
    let s = parts.next()?.ok()?;
    let ms = parts.next()?.ok()?;
    Some(((h * 60 + m) * 60 + s) * 1000 + ms)
}
fn parse(data: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    for block in data.replace('\r', "").split("\n\n") {
        let mut rows = block.lines();
        let Some((a, b)) = rows.find_map(|s| s.split_once(" --> ")) else {
            continue;
        };
        let (Some(start), Some(end)) = (timestamp(a), timestamp(b)) else {
            continue;
        };
        let mut text = String::new();
        let mut tag = false;
        for ch in rows.collect::<Vec<_>>().join(" ").chars() {
            match ch {
                '<' => tag = true,
                '>' if tag => tag = false,
                _ if !tag => text.push(ch),
                _ => {}
            }
        }
        let text = text
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">");
        if !text.is_empty() && end > start {
            lines.push(Line {
                start,
                end,
                lower: text.to_lowercase(),
                text,
            })
        }
    }
    lines.sort_by_key(|l| l.start);
    lines
}
fn extract(path: &Path, stream: &str) -> Option<Vec<Line>> {
    let out = capture::binary("ffmpeg.exe")
        .ok()?
        .args(["-nostdin", "-protocol_whitelist", "file", "-i"])
        .arg(path)
        .args(["-map", stream, "-c:s", "srt", "-f", "srt", "pipe:1"])
        .output()
        .ok()?;
    let lines = parse(&String::from_utf8_lossy(&out.stdout));
    (!lines.is_empty()).then_some(lines)
}
fn scan(path: &Path, external: Option<PathBuf>) -> Vec<Track> {
    let mut tracks = Vec::new();
    let mut files = series::sidecars(path);
    if let Some(p) = external {
        files.retain(|q| *q != p);
        files.insert(0, p);
    }
    for p in files {
        if let Some(lines) = extract(&p, "0:s:0") {
            tracks.push(Track {
                name: title(&p),
                lines,
            })
        }
    }
    if let Ok(out) = capture::binary("ffprobe.exe").and_then(|mut c| {
        Ok(c.args([
            "-protocol_whitelist",
            "file",
            "-select_streams",
            "s",
            "-show_entries",
            "stream=index,codec_name:stream_tags=language,title",
            "-of",
            "json",
        ])
        .arg(path)
        .output()?)
    }) {
        if let Ok(data) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
            for s in data["streams"].as_array().into_iter().flatten() {
                let Some(i) = s["index"].as_u64() else {
                    continue;
                };
                if matches!(
                    s["codec_name"].as_str(),
                    Some("hdmv_pgs_subtitle" | "dvd_subtitle" | "dvb_subtitle")
                ) {
                    continue;
                }
                if let Some(lines) = extract(path, &format!("0:{i}")) {
                    tracks.push(Track {
                        name: format!(
                            "Track {}  {} {}",
                            i,
                            s["tags"]["language"].as_str().unwrap_or(""),
                            s["tags"]["title"].as_str().unwrap_or("")
                        ),
                        lines,
                    });
                }
            }
        }
    }
    tracks
}
impl App {
    pub fn dialogue_time(&self) -> i64 {
        self.player.time() - self.player.delay().clamp(-86400000, 86400000)
    }
    pub fn scan_dialogue(&mut self) {
        if let Some(p) = self.queue.get(self.index) {
            let ext = self.plus.sidecar.clone().or_else(|| {
                self.settings
                    .library
                    .external
                    .iter()
                    .find(|(f, _)| f == p)
                    .map(|(_, s)| s.clone())
            });
            self.plus.dialogue.scan(p.clone(), ext)
        }
    }
    pub fn end_replay(&mut self) {
        if let Some((_, old)) = self.plus.dialogue.replay.take() {
            self.player.select(true, old);
        }
    }
    pub fn end_study(&mut self) {
        self.end_replay();
        if let Some(old) = self.plus.dialogue.native.take() {
            self.player.select(true, old);
        }
        self.plus.dialogue.auto = false;
        self.plus.dialogue.last = Option::None;
    }
    pub fn begin_study(&mut self) {
        self.end_replay();
        let d = &mut self.plus.dialogue;
        if d.native.is_none() && !d.tracks.is_empty() {
            d.native = Some(self.player.tracks(true).0);
            self.player.select(true, -1);
        }
    }
    pub unsafe fn poll_dialogue(&mut self) {
        if self
            .plus
            .dialogue
            .job
            .as_ref()
            .is_some_and(|j| j.is_finished())
        {
            let d = &mut self.plus.dialogue;
            d.tracks = d.job.take().unwrap().join().unwrap_or_default();
            if d.tracks.len() > 1 {
                d.secondary = Some(1)
            }
            let pending = d.pending.take();
            if matches!(
                self.panel.page,
                Page::Plus(Tab::Study | Tab::Search | Tab::Sources(_))
            ) {
                self.page(self.panel.page)
            }
            if let Some(action) = pending {
                self.feature(action)
            }
        }
        if !self.active {
            return;
        }
        let t = self.dialogue_time();
        if self
            .plus
            .dialogue
            .replay
            .is_some_and(|(end, _)| self.player.time() >= end)
        {
            self.end_replay()
        }
        let d = &mut self.plus.dialogue;
        if d.auto && self.player.state() == 3 {
            if let Some(last) = d.last.and_then(|i| d.lines().get(i)) {
                if t >= last.end && t < last.end + 600 {
                    self.player.pause();
                    d.last = Option::None;
                    return;
                }
            }
            d.last = d.index(t).filter(|i| d.lines()[*i].end > t)
        }
    }
}
#[test]
fn timed_text() {
    let lines = parse("1\r\n00:01:02,120 --> 00:01:04,000\r\n<i>Hello</i>\r\nthere\r\n\r\n");
    assert_eq!(lines[0].start, 62120);
    assert_eq!(lines[0].text, "Hello there");
}
#[test]
#[ignore = "requires clip with embedded and external subtitles"]
fn dialogue_tracks() {
    let path = PathBuf::from(std::env::var_os("MOONREEL_TEST_CLIP").unwrap());
    let tracks = scan(&path, Option::None);
    assert!(tracks.len() >= 2);
    assert!(tracks.iter().all(|t| !t.lines.is_empty()));
}
