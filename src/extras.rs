use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Extras,
    Search,
    Study,
    Sources(bool),
    Clips,
    Marks,
    Collection,
    Entry(usize),
    Input,
    Limit,
    Groups,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feature {
    Show(Tab),
    UndoSeek,
    Replay,
    CopyLine,
    Line(i8),
    Jump(usize),
    Study,
    Auto,
    Choose(bool, usize),
    Style(usize),
    Night,
    Finish,
    Smart,
    Mark,
    SaveLine,
    PlayMark(usize),
    DeleteMark(usize),
    Instant(u32),
    EditLast,
    ClipLine(usize),
    Range,
    Shape,
    Size,
    CustomSize,
    Frame,
    Captions,
    Webp,
    CopyFile,
    Random,
    Continue,
    Watched(usize),
    Group(usize),
    Filter(usize),
    OpenTape(usize),
    RemoveTape(usize),
    Pin(usize),
    Browse,
    GroupSeason(usize),
    SaveInput,
    LastClip,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Mark {
    pub path: PathBuf,
    pub time: i64,
    pub name: String,
    pub note: String,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Archive {
    pub marks: Vec<Mark>,
    pub watched: Vec<PathBuf>,
    pub groups: Vec<(PathBuf, String)>,
    pub added: Vec<PathBuf>,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Reading {
    pub position: [usize; 2],
    pub color: [usize; 2],
    pub size: [usize; 2],
}
#[derive(Default)]
pub struct Plus {
    pub dialogue: dialogue::Dialogue,
    pub sidecar: Option<PathBuf>,
    pub undo: Option<i64>,
    pub space: Option<Instant>,
    pub fast: bool,
    pub finish: bool,
    pub paste: String,
    pub input: Option<Result<Mark, PathBuf>>,
    pub filter: String,
    pub paths: Vec<PathBuf>,
    pub groups: Vec<String>,
    pub offset: usize,
    pub columns: usize,
    pub art: Art,
    pub span: usize,
    pub captions: bool,
}
#[derive(Default)]
pub struct Art {
    pub cache: std::collections::VecDeque<(PathBuf, i64, Vec<u8>)>,
    pub work: Option<std::thread::JoinHandle<(PathBuf, i64, Vec<u8>)>>,
}
impl Art {
    pub fn image(&mut self, p: &std::path::Path, t: i64) -> Option<&[u8]> {
        let t = t.max(0) / 1000;
        if self.work.as_ref().is_some_and(|j| j.is_finished()) {
            if let Ok(item) = self.work.take().unwrap().join() {
                self.cache.push_front(item);
                self.cache.truncate(96)
            }
        }
        if let Some(i) = self.cache.iter().position(|(q, s, _)| q == p && t == *s) {
            let data = &self.cache[i].2;
            return (!data.is_empty()).then_some(data);
        }
        if self.work.is_none() {
            let path = p.to_owned();
            self.work = Some(std::thread::spawn(move || {
                let data = thumb::decode(&path, t)
                    .or_else(|| thumb::decode(&path, 0))
                    .unwrap_or_default();
                (path, t, data)
            }))
        }
        Option::None
    }
}
pub const SPANS: [i64; 3] = [30, 10, 60];
pub const CAPS: [u32; 5] = [0, 10, 25, 50, 100];
pub const SHAPES: [&str; 4] = ["Original", "16:9", "1:1", "9:16"];
pub fn finish(ms: i64, rate: f32) -> String {
    let mut local: SYSTEMTIME = unsafe { zeroed() };
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(time: *mut SYSTEMTIME);
    }
    unsafe { GetLocalTime(&mut local) }
    let seconds = i64::from(local.wHour) * 3600
        + i64::from(local.wMinute) * 60
        + i64::from(local.wSecond)
        + (ms.max(0) as f64 / 1000. / rate as f64).round() as i64;
    format!("Ends {:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60)
}
pub fn clipboard(win: HWND, s: &str, file: bool) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(w: HWND) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, p: HANDLE) -> HANDLE;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, size: usize) -> HANDLE;
        fn GlobalLock(p: HANDLE) -> HANDLE;
        fn GlobalUnlock(p: HANDLE) -> i32;
        fn GlobalFree(p: HANDLE) -> HANDLE;
    }
    let mut data = if file {
        vec![20u16, 0, 0, 0, 0, 0, 0, 0, 1, 0]
    } else {
        vec![]
    };
    data.extend(wide(s));
    if file {
        data.push(0)
    }
    unsafe {
        let ptr = GlobalAlloc(2, data.len() * 2);
        if ptr.is_null() {
            return false;
        }
        let dst = GlobalLock(ptr);
        if dst.is_null() {
            GlobalFree(ptr);
            return false;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), dst.cast(), data.len());
        GlobalUnlock(ptr);
        let mut ok = false;
        if OpenClipboard(win) != 0 {
            ok = EmptyClipboard() != 0
                && !SetClipboardData(if file { 15 } else { 13 }, ptr).is_null();
            CloseClipboard();
        }
        if !ok {
            GlobalFree(ptr);
        }
        ok
    }
}
impl App {
    pub fn persist(&self) {
        if !self.smoke {
            self.settings.save()
        }
    }
    pub fn release_space(&mut self) -> bool {
        let tapped = self.plus.space.take().is_some() && !self.plus.fast;
        if self.plus.fast {
            self.player.speed(RATES[self.rate]);
            self.plus.fast = false;
        }
        tapped
    }
    pub unsafe fn tick_plus(&mut self) {
        if !self.plus.fast
            && self
                .plus
                .space
                .is_some_and(|i| i.elapsed().as_millis() >= 350)
            && self.player.state() == 3
        {
            self.player.speed(2.0);
            self.plus.fast = true;
            self.note("2x")
        }
        self.poll_dialogue();
    }
    pub fn mark_input(&mut self, path: PathBuf, time: i64, text: String) {
        self.plus.paste = text;
        self.plus.input = Some(Ok(Mark {
            path,
            time,
            name: String::new(),
            note: String::new(),
        }));
    }
    pub unsafe fn feature(&mut self, f: Feature) {
        use Feature::*;
        if matches!(
            f,
            Show(Tab::Clips | Tab::Study | Tab::Search | Tab::Sources(_))
                | Instant(_)
                | EditLast
                | ClipLine(_)
                | Webp
                | SaveLine
                | CopyLine
                | Line(_)
        ) && self.offer_tools(Act::Plus(f))
        {
            return;
        }
        let path = self.queue.get(self.index).cloned();
        let t = self.player.time().max(0);
        let page = self.panel.page;
        let focus = self.panel.pos;
        let active = self.active && path.is_some();
        match f {
            Show(tab) => {
                if self.view.mini {
                    self.mini()
                }
                if matches!(tab, Tab::Study | Tab::Search | Tab::Sources(_)) {
                    if !active {
                        self.note("Open a video first");
                        return;
                    }
                    self.scan_dialogue();
                    if tab == Tab::Search && page != Page::Plus(Tab::Search) {
                        self.plus.dialogue.query.clear()
                    }
                }
                if tab == Tab::Collection
                    && !matches!(page, Page::Plus(Tab::Entry(_) | Tab::Input | Tab::Groups))
                {
                    self.plus.filter.clear();
                    self.plus.offset = 0
                }
                self.page(Page::Plus(tab));
                return;
            }
            Finish => {
                self.plus.finish = !self.plus.finish;
                self.panel.dismiss();
                return;
            }
            Smart => self.settings.library.exact_resume = !self.settings.library.exact_resume,
            Night => {
                self.settings.prefs.night = !self.settings.prefs.night;
                self.reopen();
                self.note(if self.settings.prefs.night {
                    "Night audio on"
                } else {
                    "Night audio off"
                });
            }
            UndoSeek => {
                self.panel.dismiss();
                if let Some(old) = self.plus.undo.take() {
                    self.seek_source(old)
                } else {
                    self.note("No previous seek")
                }
                return;
            }
            Replay if active => {
                self.panel.dismiss();
                self.end_replay();
                let old = self.player.tracks(true).0;
                if self.plus.dialogue.native.is_none() && old < 0 {
                    if let Some((id, _)) = self
                        .player
                        .tracks(true)
                        .1
                        .into_iter()
                        .find(|(i, _)| *i >= 0)
                    {
                        self.player.select(true, id);
                    } else {
                        self.scan_dialogue();
                    }
                }
                self.seek_source(t - 8000);
                self.plus.dialogue.replay = Some((t, old));
                if self.player.state() == 4 {
                    self.player.pause()
                }
                return;
            }
            Study if active => {
                if self.plus.dialogue.native.is_some() {
                    self.end_study()
                } else {
                    self.begin_study()
                }
            }
            Auto if active => {
                self.begin_study();
                let d = &mut self.plus.dialogue;
                d.auto = !d.auto;
                d.last = Option::None
            }
            Style(i) => {
                let r = &mut self.settings.library.reading;
                let j = i / 3;
                match i % 3 {
                    0 => r.position[j] = (r.position[j] + 1) % 4,
                    1 => r.color[j] = (r.color[j] + 1) % 4,
                    _ => r.size[j] = (r.size[j] + 1) % 3,
                }
            }
            Choose(second, i) => {
                let d = &mut self.plus.dialogue;
                if second {
                    d.secondary = (i < d.tracks.len()).then_some(i)
                } else if i < d.tracks.len() {
                    d.primary = i;
                    if d.secondary == Some(i) {
                        d.secondary = Option::None
                    }
                }
                self.begin_study();
                self.page(Page::Plus(Tab::Study));
                return;
            }
            CopyLine | SaveLine | Line(_) | Jump(_) | ClipLine(_) if active => {
                self.scan_dialogue();
                let now = self.dialogue_time();
                let d = &mut self.plus.dialogue;
                if d.job.is_some() {
                    d.pending = Some(f);
                    self.note("Reading subtitles...");
                    return;
                }
                let i = match f {
                    Jump(i) | ClipLine(i) => Some(i),
                    Line(1) => Some(d.lines().partition_point(|l| l.start <= now + 50)),
                    Line(-1) => d
                        .lines()
                        .partition_point(|l| l.start < now - 250)
                        .checked_sub(1),
                    Line(_) => d.index(now),
                    _ => d.current(now).and_then(|_| d.index(now)),
                };
                let Some(line) = i.and_then(|i| d.lines().get(i)).cloned() else {
                    self.note("No subtitle line");
                    self.panel.dismiss();
                    return;
                };
                self.panel.dismiss();
                let start = line.start + self.player.delay();
                match f {
                    CopyLine => {
                        let ok = clipboard(self.win, &line.text, false);
                        self.note(if ok {
                            "Subtitle copied"
                        } else {
                            "Clipboard unavailable"
                        })
                    }
                    SaveLine => {
                        self.mark_input(path.unwrap(), start, line.text);
                        self.page(Page::Plus(Tab::Input))
                    }
                    ClipLine(_) => self.open_excerpt(
                        (start - 500).max(0),
                        line.end + self.player.delay() + 500,
                        false,
                    ),
                    _ => {
                        self.seek_source(start);
                        if self.player.state() == 4 {
                            self.player.pause()
                        }
                    }
                }
                return;
            }
            Mark if active => {
                self.mark_input(path.unwrap(), t, String::new());
                self.page(Page::Plus(Tab::Input));
                return;
            }
            SaveInput => {
                let val = self.plus.paste.trim().to_owned();
                if page == Page::Plus(Tab::Limit) {
                    if let Ok(n @ 1..=4096) = val.parse::<u32>() {
                        self.editor.output.custom = n;
                        self.page(Page::Plus(Tab::Clips));
                    } else {
                        self.panel.foot = "Choose a whole number from 1 to 4096 MB".into()
                    }
                    return;
                }
                match self.plus.input.take() {
                    Some(Ok(mut m)) => {
                        let (name, note) = val.split_once('|').unwrap_or((&val, ""));
                        m.name = if name.trim().is_empty() {
                            title(&m.path)
                        } else {
                            name.trim().into()
                        };
                        m.note = note.trim().into();
                        let ar = &mut self.settings.library.archive;
                        ar.marks.insert(0, m);
                        self.persist();
                        self.page(Page::Plus(Tab::Marks))
                    }
                    Some(Err(p)) => {
                        let ar = &mut self.settings.library.archive;
                        ar.groups.retain(|(q, _)| *q != p);
                        if !val.is_empty() {
                            ar.groups.push((p, val))
                        }
                        self.plus.filter.clear();
                        self.persist();
                        self.page(Page::Plus(Tab::Collection))
                    }
                    _ => {}
                }
                return;
            }
            DeleteMark(i) => {
                let marks = &mut self.settings.library.archive.marks;
                if i < marks.len() {
                    marks.remove(i);
                }
            }
            PlayMark(i) => {
                if let Some(m) = self.settings.library.archive.marks.get(i).cloned() {
                    if !m.path.is_file() {
                        self.panel.foot = "File unavailable".into();
                        return;
                    }
                    self.panel.dismiss();
                    if active && path.as_ref() == Some(&m.path) {
                        self.seek_source(m.time)
                    } else {
                        self.load(vec![m.path]);
                        self.view.reload = Some((m.time, false))
                    }
                }
                return;
            }
            Instant(_) | EditLast | Range | Shape | Size | CustomSize | Frame | Captions | Webp
            | CopyFile | LastClip => {
                self.clip_action(f);
                return;
            }
            Random | Continue | Watched(_) | Group(_) | Filter(_) | OpenTape(_) | RemoveTape(_)
            | Pin(_) | Browse | GroupSeason(_) => {
                self.collection_action(f);
                return;
            }

            _ => {
                self.panel.dismiss();
                self.note("Open a video first");
                return;
            }
        }
        self.persist();
        if self.panel.open() {
            self.page(page);
            self.panel.focus(focus)
        }
    }
}
