use super::*;
use std::{
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc,
    },
    thread::JoinHandle,
};
#[derive(Clone, Debug)]
pub struct Clip {
    pub path: PathBuf,
    pub start: i64,
    pub end: i64,
}
impl Clip {
    pub fn len(&self) -> i64 {
        self.end - self.start
    }
}
#[derive(Clone)]
pub struct Cue {
    pub text: String,
    pub start: i64,
    pub end: i64,
    pub pixel: bool,
}
#[derive(Default, Clone)]
pub struct Sequence {
    pub clips: Vec<Clip>,
    pub cues: Vec<Cue>,
    pub at: i64,
    pub selected: usize,
    pub cue: Option<usize>,
}
impl Sequence {
    pub fn offset(&self, i: usize) -> i64 {
        self.clips.iter().take(i).map(Clip::len).sum()
    }
    pub fn total(&self) -> i64 {
        self.offset(self.clips.len())
    }
    pub fn locate(&self, at: i64) -> usize {
        let mut end = 0;
        self.clips
            .iter()
            .position(|c| {
                end += c.len();
                at < end
            })
            .unwrap_or(self.clips.len().saturating_sub(1))
    }
    fn constrain(&mut self) {
        let total = self.total();
        self.at = self.at.clamp(0, total);
        self.selected = self.selected.min(self.clips.len().saturating_sub(1));
        self.cues.retain(|c| c.start < total);
        for c in &mut self.cues {
            c.end = c.end.min(total)
        }
        self.cue = Option::None;
    }
    fn cut(&mut self, op: Op) -> bool {
        let i = self.selected;
        let offset = self.offset(i);
        let Some(c) = self.clips.get_mut(i) else {
            return false;
        };
        let pos = self.at - offset;
        match op {
            Op::Split | Op::In | Op::Out if pos >= 100 && c.len() - pos >= 100 => {
                let t = c.start + pos;
                match op {
                    Op::Split => {
                        let mut right = c.clone();
                        right.start = t;
                        c.end = t;
                        self.clips.insert(i + 1, right);
                        self.selected = i + 1;
                    }
                    Op::In => {
                        c.start = t;
                        self.at = offset
                    }
                    _ => c.end = t,
                }
            }
            Op::Delete => {
                if let Some(n) = self.cue {
                    self.cues.remove(n);
                } else {
                    self.clips.remove(i);
                    self.at = offset;
                }
            }
            _ => return false,
        }
        self.constrain();
        true
    }
    fn reorder(&mut self, i: usize, j: usize) {
        let c = self.clips.remove(i);
        self.clips.insert(j, c);
        self.selected = j;
        self.at = self.offset(j);
        self.cue = Option::None;
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Split,
    Clear,
    In,
    Out,
    Delete,
    Undo,
    Text,
    Font,
    MP4,
    Gif,
    Cancel,
    Track(usize),
    Cue(usize, i8),
    Ruler,
    Done,
}
#[derive(Default)]
pub struct Editor {
    pub output: clips::Output,
    pub open: bool,
    pub seq: Sequence,
    pub width: i32,
    pub inset: i32,
    pub draft: Option<String>,
    pub drag: Option<(i32, Op, Sequence)>,
    pub history: Vec<Sequence>,
    pub importing: Option<JoinHandle<(Vec<Clip>, usize)>>,
    pub worker: Option<JoinHandle<anyhow::Result<()>>>,
    pub progress: Arc<AtomicU8>,
    pub status: String,
    pub result: Option<PathBuf>,
}
impl Editor {
    pub fn remember(&mut self, s: Sequence) {
        self.history.push(s);
        if self.history.len() > 40 {
            self.history.remove(0);
        }
    }
    pub fn time(&self, x: i32) -> i64 {
        let w = self.width.max(1);
        (x - 10 - self.inset).clamp(0, w) as i64 * self.seq.total() / w as i64
    }
    pub fn px(&self, t: i64) -> i32 {
        10 + self.inset + (t * self.width as i64 / self.seq.total().max(1)) as i32
    }
    pub fn import(&mut self, paths: Vec<PathBuf>) {
        if self.importing.is_some() {
            self.status = "Import busy".into();
            return;
        }
        let limit = 48usize.saturating_sub(self.seq.clips.len());
        self.status = "Reading clips...".into();
        self.importing = Some(std::thread::spawn(move || {
            let paths = files(paths);
            let n = paths.len();
            let list: Vec<_> = paths
                .into_iter()
                .take(limit)
                .filter_map(|p| render::import(p).ok())
                .collect();
            let missed = n - list.len();
            (list, missed)
        }))
    }
    pub fn poll(&mut self) -> Option<String> {
        if self.importing.as_ref().is_some_and(|j| j.is_finished()) && self.drag.is_none() {
            let (mut clips, mut missed) = self.importing.take().unwrap().join().unwrap_or_default();
            let limit = 48usize.saturating_sub(self.seq.clips.len());
            missed += clips.len().saturating_sub(limit);
            clips.truncate(limit);
            let n = clips.len();
            if n > 0 {
                self.remember(self.seq.clone());
                self.seq.clips.extend(clips);
            }
            self.status = format!("{n} added / {missed} skipped");
        }
        if self.worker.as_ref().is_some_and(|j| j.is_finished()) {
            let result = self.worker.take().unwrap().join();
            self.status = if matches!(result, Ok(Ok(()))) {
                r"Saved in Videos\Moonreel".into()
            } else {
                self.result = Option::None;
                if self.progress.load(Ordering::Relaxed) == 255 {
                    "Export cancelled".into()
                } else {
                    match result {
                        Ok(Err(err))
                            if err.to_string().contains("size limit")
                                || err.to_string().contains("Size limit") =>
                        {
                            "Increase the size limit or shorten the clip".into()
                        }
                        _ => "Export failed".into(),
                    }
                }
            };
            return Some(self.status.clone());
        }
        Option::None
    }
    pub fn begin(&mut self, op: Op, x: i32) {
        if matches!(op,Op::Track(i) if i>=self.seq.clips.len())
            || matches!(op,Op::Cue(i,_) if i>=self.seq.cues.len())
        {
            return;
        }
        self.status.clear();
        self.drag = Some((x, op, self.seq.clone()));
        match op {
            Op::Track(i) => {
                self.seq.selected = i;
                self.seq.cue = Option::None;
                self.seq.at = self
                    .time(x)
                    .clamp(self.seq.offset(i), self.seq.offset(i + 1));
            }
            Op::Ruler => {
                self.seq.at = self.time(x);
                self.seq.selected = self.seq.locate(self.seq.at);
                self.seq.cue = Option::None;
            }
            Op::Cue(i, _) => {
                self.seq.cue = Some(i);
                self.seq.at = self.seq.cues[i].start;
                self.seq.selected = self.seq.locate(self.seq.at)
            }
            _ => {}
        }
    }
    pub fn motion(&mut self, x: i32) {
        let Some((start, op, old)) = &self.drag else {
            return;
        };
        let t = self.time(x);
        match *op {
            Op::Ruler => {
                self.seq.at = t;
                self.seq.selected = self.seq.locate(t)
            }
            Op::Cue(i, edge) => {
                let dt = t - self.time(*start);
                let total = self.seq.total();
                let was = &old.cues[i];
                let c = &mut self.seq.cues[i];
                let min = 100.min(was.end - was.start);
                match edge {
                    -1 => c.start = (was.start + dt).clamp(0, was.end - min),
                    1 => c.end = (was.end + dt).clamp(was.start + min, total),
                    _ => {
                        let len = was.end - was.start;
                        c.start = (was.start + dt).clamp(0, total - len);
                        c.end = c.start + len;
                    }
                }
                self.seq.at = if edge == 1 { c.end } else { c.start };
                self.seq.selected = self.seq.locate(self.seq.at);
            }
            _ => {}
        }
    }
    pub fn release(&mut self, x: i32) {
        self.motion(x);
        if let Some((start, op, old)) = self.drag.take() {
            if let Op::Track(i) = op {
                let j = self.seq.locate(self.time(x));
                if i != j && (x - start).abs() > 3 {
                    self.remember(old);
                    self.seq.reorder(i, j)
                }
            } else if matches!(op, Op::Cue(..)) && start != x {
                self.remember(old)
            }
        }
    }
    pub fn action(&mut self, op: Op, smoke: bool) {
        self.status.clear();
        if self.drag.is_some() {
            return;
        }
        let before = self.seq.clone();
        match op {
            Op::Clear => {
                self.seq = Sequence::default();
                self.status = "Timeline cleared / Ctrl+Z to undo".into();
            }
            Op::Undo => {
                if let Some(seq) = self.history.pop() {
                    self.seq = seq
                }
                return;
            }
            Op::Cancel => {
                self.progress.store(255, Ordering::Relaxed);
                return;
            }
            _ if self.seq.clips.is_empty() => {
                self.status = "Import a video".into();
                return;
            }
            Op::Text => {
                self.draft = Some(
                    self.seq
                        .cue
                        .map(|i| self.seq.cues[i].text.clone())
                        .unwrap_or_default(),
                );
                return;
            }
            Op::Done => {
                let Some(text) = self.draft.take().filter(|v| !v.trim().is_empty()) else {
                    return;
                };
                if let Some(i) = self.seq.cue {
                    self.seq.cues[i].text = text;
                    self.seq.cues[i].pixel = false
                } else {
                    let end = self.seq.total();
                    let start = self.seq.at.min((end - 100).max(0));
                    self.seq.cue = Some(self.seq.cues.len());
                    self.seq.cues.push(Cue {
                        text,
                        start,
                        end: (start + 3000).min(end),
                        pixel: false,
                    });
                }
            }
            Op::Font => {
                if let Some(i) = self.seq.cue {
                    let c = &mut self.seq.cues[i];
                    if c.text
                        .chars()
                        .any(|ch| ch != ' ' && ui::font::glyph(ch) == [0; 7])
                    {
                        self.status = "Use plain font for this text".into();
                        return;
                    }
                    c.pixel = !c.pixel;
                } else {
                    return;
                }
            }
            Op::MP4 | Op::Gif => {
                if self.worker.is_some() {
                    return;
                }
                let gif = op == Op::Gif;
                self.send(before, if gif { "gif" } else { "mp4" }, smoke);
                return;
            }
            Op::Split if self.seq.clips.len() >= 48 => {
                self.status = "48 clip limit".into();
                return;
            }
            _ => {
                if !self.seq.cut(op) {
                    self.status = "Cut inside a clip".into();
                    return;
                }
            }
        }
        self.remember(before);
    }
}
impl App {
    pub fn advance_edit(&mut self, state: i32) -> bool {
        if !self.editor.open
            || !self.loaded
            || !self.active
            || self.editor.drag.is_some()
            || !matches!(state, 3 | 6)
        {
            return false;
        }
        let s = &mut self.editor.seq;
        let Some(c) = s.clips.get(s.selected) else {
            return false;
        };
        if self.queue.get(self.index) != Some(&c.path) {
            return false;
        }
        let t = self.player.time();
        if state == 3 && t < c.end {
            s.at = s.offset(s.selected) + (t - c.start).max(0);
            return false;
        }
        s.at = s.offset(s.selected + 1);
        if s.selected + 1 < s.clips.len() && !self.sleep_at_end {
            s.selected += 1;
            self.preview_cut(true)
        } else {
            if state == 3 {
                self.player.pause()
            } else {
                self.active = false;
            }
            self.sleep_at_end = false;
            self.editor.status = "Preview complete".into();
        }
        true
    }
    pub fn show_source(&mut self) {
        self.preview_cut(false)
    }
    pub fn preview_cut(&mut self, playing: bool) {
        let s = &self.editor.seq;
        let Some(c) = s.clips.get(s.selected) else {
            return;
        };
        let t = (s.at - s.offset(s.selected) + c.start).clamp(c.start, c.end - 1);
        let index = self
            .queue
            .iter()
            .position(|p| p == &c.path)
            .unwrap_or_else(|| {
                self.queue.push(c.path.clone());
                self.queue.len() - 1
            });
        self.capture.reset();
        if self.active && self.index == index && self.loaded && matches!(self.player.state(), 3 | 4)
        {
            if (self.player.state() == 3) != playing {
                self.player.pause()
            }
            self.player.seek(t);
        } else {
            self.play(index);
            self.view.reload = Some((t, !playing));
        }
    }
}
