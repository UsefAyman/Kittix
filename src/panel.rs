use super::*;
use std::path::Path;
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Plus(Tab),
    #[default]
    Closed,
    Welcome(bool),
    Picker,
    Classic(usize),
    Updates,
    News,
    About,
    Info,
    Devices,
    Menu,
    Queue,
    Settings,
    Addons,
    Component(components::Kind, bool),
    Video,
    Style,
    Keys,
    Sleep,
    Themes,
    Intermission,
    ClearHistory,
    ReplaceMix,
    Shelf,
    Tools,
    Chapters,
    Speed,
    Tracks(bool),
    Browse(Act),
    Help,
}
#[derive(Clone)]
pub enum Cmd {
    Update(updates::Action),
    Component(components::Kind, bool),
    Configure(welcome::Choice),
    Device(std::ffi::CString),
    Do(Feature),
    Tool(Tool),
    Palette(usize),
    Forget,
    Bind(u32),
    Timer(u64),
    EndTimer,
    SaveMix,
    ConfirmMix,
    LoadMix,
    RecentFile(PathBuf),
    Sidecar(PathBuf),
    PageLink(Page),
    Go(Act),
    Chapter(i64),
    Rate(usize),
    Track(bool, i32),
    Delay(i64),
    Toggle(u8),
    Jump(usize),
    Path(PathBuf),
    Use,
    Drives,
    Empty,
}
pub struct Row {
    pub name: String,
    pub hint: String,
    pub cmd: Cmd,
    pub marked: bool,
}
#[derive(Default)]
pub struct Panel {
    pub page: Page,
    pub menu_root: Option<usize>,
    pub switched: bool,
    pub pending: Option<(usize, Instant)>,
    pub rows: Vec<Row>,
    pub caption: String,
    pub foot: String,
    pub pos: usize,
    pub offset: usize,
    pub count: usize,
    pub dir: PathBuf,
    pub selected: Vec<PathBuf>,
    pub anchor: Option<(i32, i32)>,
    pub bounds: RECT,
    pub search: Option<String>,
    pub found: bool,
    pub binding: Option<u32>,
}
impl Panel {
    pub fn open(&self) -> bool {
        self.page != Page::Closed
    }
    pub fn dismiss(&mut self) {
        self.search = Option::None;
        self.page = Page::Closed;
        self.menu_root = Option::None;
        self.switched = false;
        self.pending = Option::None;
        self.rows.clear();
        self.selected.clear();
        self.anchor = Option::None;
    }
    pub(crate) fn push(
        &mut self,
        s: impl Into<String>,
        hint: impl Into<String>,
        cmd: Cmd,
        marked: bool,
    ) {
        self.rows.push(Row {
            name: s.into(),
            hint: hint.into(),
            cmd,
            marked,
        });
    }
    pub fn focus(&mut self, i: usize) {
        self.pos = i.min(self.rows.len().saturating_sub(1));
        self.offset = self
            .offset
            .min(self.pos)
            .max((self.pos + 1).saturating_sub(self.count.max(1)))
    }
    pub fn find(&mut self, next: bool) {
        let Some(query) = self.search.as_ref() else {
            return;
        };
        let query = query.to_lowercase();
        let n = self.rows.len();
        let start = if next { self.pos + 1 } else { 0 };
        let result = (0..n).map(|i| (start + i) % n).find(|&i| {
            matches!(
                self.rows[i].cmd,
                Cmd::Jump(_) | Cmd::Path(_) | Cmd::RecentFile(_)
            ) && self.rows[i].name.to_lowercase().contains(&query)
        });
        self.found = result.is_some();
        if let Some(i) = result {
            self.focus(i)
        }
    }
    pub fn find_char(&mut self, code: u32) {
        if let Some(q) = self.search.as_mut() {
            if let Some(c) = char::from_u32(code).filter(|c| !c.is_control()) {
                if q.chars().count() < 38 {
                    q.push(c);
                    self.find(false)
                }
            }
        }
    }
    fn browse(&mut self, mode: Act) {
        self.caption = match mode {
            Folder => "Open folder",
            Sub => "Load subtitle",
            Add => "Add to queue",
            CollectFiles => "Add to Tape Collection",
            Import => "Add video clips",
            _ => "Open file",
        }
        .into();
        self.foot = if matches!(mode, Add | Open | Import) {
            "Space: select   Enter: open   Backspace: up"
        } else {
            "Enter: open   Backspace: up   Esc: cancel"
        }
        .into();
        if self.dir.as_os_str().is_empty() {
            let home = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_default();
            for name in ["Videos", "Downloads", "Desktop", "Music", "Documents"] {
                let p = home.join(name);
                if p.is_dir() {
                    self.push(name, "DIR", Cmd::Path(p), false)
                }
            }
            let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
            for n in 0..26 {
                if mask & (1 << n) != 0 {
                    let name = format!("{}:\\", (b'A' + n) as char);
                    self.push(&name, "DRIVE", Cmd::Path(name.clone().into()), false)
                }
            }
            return;
        }
        self.push("This PC", "Drives", Cmd::Drives, false);
        if let Some(up) = self.dir.parent().map(Path::to_owned) {
            self.push("..", "Up", Cmd::Path(up), false)
        }
        let Ok(read) = std::fs::read_dir(&self.dir) else {
            self.foot = "Folder unavailable. Choose another location.".into();
            return;
        };
        if mode == CollectFiles {
            self.push("Add this folder", "Enter", Cmd::Use, true);
        }
        if mode == Folder {
            self.push("Play this folder", "Enter", Cmd::Use, true);
        }
        if !self.selected.is_empty() {
            self.push(
                format!("Open {} selected", self.selected.len()),
                "Enter",
                Cmd::Use,
                true,
            );
        }
        let mut items: Vec<_> = read
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                let d = path.is_dir();
                if !d && (mode == Folder || subtitle(&path) != (mode == Sub)) {
                    return Option::None;
                }
                Some((!d, path))
            })
            .collect();
        items.sort_by_cached_key(|(file, p)| (*file, media::key(p)));
        for (file, p) in items {
            let marked = self.selected.contains(&p);
            self.push(
                title(&p),
                if file {
                    ext(&p).to_uppercase()
                } else {
                    "DIR".into()
                },
                Cmd::Path(p),
                marked,
            )
        }
    }
}
impl App {
    pub unsafe fn page(&mut self, page: Page) {
        use Cmd::*;
        if self.addons.job.is_none() {
            self.addons.resume = Option::None;
        }
        if !matches!(page, Page::Welcome(true) | Page::Picker) {
            self.defaults = false;
        }
        let p = &mut self.panel;
        p.binding = Option::None;
        p.search = Option::None;
        p.rows.clear();
        p.menu_root = if let Page::Classic(id) = page {
            Some(id)
        } else {
            Option::None
        };
        p.pending = Option::None;
        p.switched = false;
        p.page = page;
        p.pos = 0;
        p.offset = 0;
        p.foot.clear();
        p.anchor = Option::None;
        self.hover = None;
        self.last_mouse = Instant::now();
        let mark = |v| if v { "ON" } else { "OFF" };
        match page {
            Page::News | Page::Updates => self.update_page(page),
            Page::Addons | Page::Component(..) => self.addon_page(page),
            Page::Plus(tab) => self.plus_menu(tab),
            Page::Closed => p.dismiss(),
            Page::Classic(id) => self.classic(id),
            Page::Devices | Page::Info | Page::About => self.information(page),
            Page::Menu => {
                p.caption = "Playback".into();
                for (name, hint, a) in [
                    ("Open file", "Ctrl+O", Open),
                    ("Open folder", "Ctrl+Shift+O", Folder),
                    ("Quick tools", "F10", Plus(Feature::Show(Tab::Extras))),
                    (
                        "Tape Collection",
                        "F8",
                        Plus(Feature::Show(Tab::Collection)),
                    ),
                    ("Tape shelf", "R", Recent),
                    ("Queue", "L", List),
                    ("Chapters", "C", Chapters),
                    ("Playback tools", "T", Tools),
                    ("Advanced controls", "F6", Advanced),
                    ("Quick Edit", "F7", Quick),
                    ("Audio track", "A", Audio),
                    ("Subtitles", "V", Sub),
                    ("Playback speed", "[ ]", Speed),
                    ("Fullscreen", "F", Full),
                    ("Settings", ",", Prefs),
                    ("Shortcuts", "F1", Help),
                ] {
                    let hint = if hint.len() == 1 && hint.as_bytes()[0].is_ascii_uppercase() {
                        self.settings.library.hint(hint.chars().next().unwrap())
                    } else {
                        hint.into()
                    };
                    p.push(name, hint, Go(a), false)
                }
            }
            Page::Help => {
                p.caption = "Shortcuts".into();
                for (name, hint) in [
                    ("Play / pause", "Space"),
                    ("Hold for 2x", "Space"),
                    ("Collection / study / quick tools", "F8 / F9 / F10"),
                    ("Kittix Search / Kittix Clips", "Ctrl+F / Ctrl+E"),
                    ("Instant replay clip", "Ctrl+Shift+S"),
                    ("Dialogue replay / copy", "Ctrl+D / Ctrl+C"),
                    ("Bookmark / saved scenes", "Ctrl+B / Ctrl+M"),
                    ("Save vocabulary / undo seek", "Ctrl+G / Ctrl+Z"),
                    ("Audio earlier / later", "J / K"),
                    ("Quick Edit / split", "F7 / Ctrl+K"),
                    ("Advanced / record", "F6 / Ctrl+R"),
                    ("Previous / next frame", "Shift+, / ."),
                    ("Screenshot / pin / mini", "X / Y / I"),
                    ("Stop", "S"),
                    ("Chapters / playback tools", "C / T"),
                    ("Next frame / A-B loop", ". / B"),
                    ("Seek 5 / 30 seconds", "Left / Right + Shift"),
                    ("Restart", "Home"),
                    ("Previous / next", "P / N"),
                    ("Volume / mute", "Up / Down / M"),
                    ("Queue / add files", "L / Ctrl+L"),
                    ("Find in queue or folder", "Ctrl+F / F3"),
                    ("Audio / subtitles", "A / V"),
                    ("Subtitle delay", "G / H"),
                    ("Speed / reset", "[ ] / Backspace"),
                    ("Fullscreen", "F / Esc"),
                    ("Settings", ","),
                ] {
                    let hint = hint
                        .split(" / ")
                        .map(|part| {
                            if part.len() == 1 && part.as_bytes()[0].is_ascii_uppercase() {
                                self.settings.library.hint(part.chars().next().unwrap())
                            } else {
                                part.into()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" / ");
                    p.push(name, hint, Empty, false)
                }
            }
            Page::Intermission => {
                p.caption = "Up next".into();
                p.push(
                    title(&self.queue[self.index + 1]),
                    "Play now",
                    Go(Next),
                    true,
                );
                p.push("Cancel", "Esc", Go(Dismiss), false);
                p.foot = "Playing in 8s   Esc to cancel".into()
            }
            Page::Welcome(step) => self.welcome(step),
            Page::Themes | Page::Picker => {
                p.caption = "Themes".into();
                for (i, name) in ui::NAMES.into_iter().enumerate() {
                    p.push(name, "", Palette(i), self.settings.library.theme == i)
                }
            }
            Page::ReplaceMix => {
                p.caption = "Replace saved mixtape?".into();
                p.push("Keep saved tape", "Esc", PageLink(Page::Queue), false);
                p.push(
                    format!("Save {} files instead", self.queue.len()),
                    "",
                    ConfirmMix,
                    false,
                );
            }
            Page::ClearHistory => {
                p.caption = "Clear local history?".into();
                p.push("Cancel", "Esc", Go(Dismiss), false);
                p.foot = "Includes all saved scenes and collections".into();
                p.push("Clear history, pins and mixtape", "", Forget, false)
            }
            Page::Shelf => {
                p.caption = "Tape shelf".into();
                p.foot = "Enter: play   Space: pin / unpin   Del: forget".into();
                for f in &self.settings.library.recent {
                    let t = self.settings.resume(f);
                    p.push(
                        title(f),
                        if !f.exists() {
                            "Missing".into()
                        } else if t > 0 {
                            clock(t)
                        } else {
                            "Replay".into()
                        },
                        RecentFile(f.clone()),
                        t > 0,
                    )
                }
                if p.rows.is_empty() {
                    p.push("Your recent files will appear here", "", Empty, false)
                }
            }
            Page::Keys => {
                p.caption = "Keyboard shortcuts".into();
                p.foot = "Select a command to swap letter keys".into();
                for &(c, name) in library::ACTIONS {
                    p.push(name, self.settings.library.hint(c), Bind(c as u32), false)
                }
                p.push("Restore defaults", "", Bind(0), false)
            }
            Page::Sleep => {
                p.caption = "Sleep timer".into();
                if self.active {
                    p.push("End of this file", "", EndTimer, self.sleep_at_end)
                }
                for m in [0, 15, 30, 45, 60, 90, 120] {
                    p.push(
                        if m == 0 {
                            "Off".into()
                        } else {
                            format!("{m} minutes")
                        },
                        "",
                        Timer(m),
                        m == 0 && self.sleep.is_none() && !self.sleep_at_end,
                    )
                }
                if let Some(t) = self.sleep {
                    p.foot = format!(
                        "{} min left",
                        t.saturating_duration_since(Instant::now())
                            .as_secs()
                            .div_ceil(60)
                    )
                }
            }
            Page::Settings => {
                p.caption = "Preferences".into();
                p.push(
                    "Optional Features / Add-ons",
                    ">",
                    PageLink(Page::Addons),
                    false,
                );
                p.push(
                    "Welcome and setup",
                    " >",
                    PageLink(Page::Welcome(false)),
                    false,
                );
                p.push(
                    associations::default_label(),
                    "Windows Settings",
                    Configure(welcome::Choice::Register),
                    false,
                );
                p.push(
                    "Playback controls",
                    if self.settings.library.center {
                        "Center"
                    } else {
                        "Left"
                    },
                    Configure(welcome::Choice::Alignment),
                    false,
                );
                p.push(
                    "Auto-hide in fullscreen",
                    mark(!self.settings.library.keep_controls),
                    Configure(welcome::Choice::Hide),
                    !self.settings.library.keep_controls,
                );
                p.push(
                    "Button sounds",
                    mark(self.settings.library.sfx),
                    Configure(welcome::Choice::Sound),
                    self.settings.library.sfx,
                );
                for (i, (name, v)) in [
                    ("Auto-play next", !self.settings.no_next),
                    ("Resume unfinished files", !self.settings.no_resume),
                    ("Repeat current file", self.settings.repeat),
                    ("Group matching episodes", !self.settings.library.no_series),
                    ("Match sidecar subtitles", !self.settings.library.no_match),
                    ("Save playback history", !self.settings.library.no_history),
                    ("Right-drag gestures", !self.settings.library.no_gestures),
                    ("Intermission", self.settings.library.intermission),
                ]
                .into_iter()
                .enumerate()
                {
                    p.push(name, mark(v), Toggle(i as u8), v)
                }
                p.push(
                    "Playback speed",
                    format!("{}x", RATES[self.rate]),
                    Go(Speed),
                    false,
                );
                p.push("Themes", ">", Go(Themes), false);
                p.push("Clear history", "", PageLink(Page::ClearHistory), false);
                p.push("Letter keys", ">", Go(Keys), false);
                p.push(
                    "Sleep timer",
                    ">",
                    Go(Sleep),
                    self.sleep.is_some() || self.sleep_at_end,
                );
                p.push("Shortcuts", "F1", Go(Help), false);
            }
            Page::Video => p.video_tools(&self.view, self.player.audio_delay()),
            Page::Style => p.subtitle_style(&self.settings.prefs),
            Page::Tools => {
                p.caption = "Playback tools".into();
                p.push("Video and sound", ">", Go(VideoOptions), false);
                p.push("Subtitle style", ">", Go(SubStyle), false);
                p.push(
                    "Save screenshot",
                    "X",
                    Go(UseTool(crate::Tool::Shot)),
                    false,
                );
                p.push("Always on top", "Y", Tool(crate::Tool::Pin), self.view.pin);
                p.push(
                    if self.player.video() {
                        "Mini player"
                    } else {
                        "Compact audio"
                    },
                    "I",
                    Go(UseTool(crate::Tool::Mini)),
                    false,
                );
                p.push(
                    "Sleep timer",
                    ">",
                    Go(Sleep),
                    self.sleep.is_some() || self.sleep_at_end,
                );
                p.push("Step one frame", ".", Go(Step), false);
                p.push(
                    if self.loop_b.is_some() {
                        "Clear A-B loop"
                    } else if self.loop_a.is_some() {
                        "Set loop end"
                    } else {
                        "Set loop start"
                    },
                    "B",
                    Go(LoopPoint),
                    self.loop_b.is_some(),
                );
            }
            Page::Chapters => {
                p.caption = "Chapters".into();
                p.foot = "Page Up / Page Down   Previous / Next".into();
                let current = self.chapters.partition_point(|c| c.0 <= self.player.time());
                for (i, (time, name)) in self.chapters.iter().enumerate() {
                    p.push(name, clock(*time), Chapter(*time), i + 1 == current)
                }
                p.pos = current.saturating_sub(1);
                if p.rows.is_empty() {
                    p.push("No embedded chapters", "", Empty, false)
                }
            }
            Page::Speed => {
                p.caption = "Playback speed".into();
                for i in [4, 5, 0, 1, 2, 3] {
                    if i == self.rate {
                        p.pos = p.rows.len()
                    }
                    p.push(
                        format!("{}x", RATES[i]),
                        if i == 0 { "Normal" } else { "" },
                        Rate(i),
                        i == self.rate,
                    )
                }
            }
            Page::Queue => {
                p.caption = format!("Queue  /  {}", self.queue.len());
                p.foot = "Del: remove   Ctrl+Up/Down: move   Ctrl+L: add".into();
                p.push("Add files", "Ctrl+L", Go(Add), false);
                for (i, f) in self.queue.iter().enumerate() {
                    p.push(title(f), format!("{:02}", i + 1), Jump(i), i == self.index)
                }
                if !self.queue.is_empty() {
                    p.pos = self.index + 1;
                    if !self.settings.library.no_history {
                        let name = if self.settings.library.mix.is_empty() {
                            "Save as mixtape"
                        } else {
                            "Replace saved mixtape"
                        };
                        p.push(name, "Ctrl+S", SaveMix, false)
                    }
                }
                if !self.settings.library.mix.is_empty() {
                    p.push(
                        format!("Load mixtape  /  {}", self.settings.library.mix.len()),
                        "Ctrl+R",
                        LoadMix,
                        false,
                    )
                }
            }
            Page::Tracks(sub) => {
                p.caption = if sub { "Subtitles" } else { "Audio track" }.into();
                if !self.active {
                    p.push("Open a file first", "Ctrl+O", Go(Open), false);
                    return;
                }
                let (id, tracks) = self.player.tracks(sub);
                for (n, s) in tracks {
                    p.push(s, "", Track(sub, n), n == id)
                }
                if sub {
                    for file in series::sidecars(&self.queue[self.index]) {
                        p.push(title(&file), "FILE", Sidecar(file), false)
                    }
                    p.push("Subtitle style", ">", Go(SubStyle), false);
                    p.push("Load subtitle file", "SRT / ASS", Go(External), false);
                    p.push("Show earlier", "G", Delay(-100), false);
                    p.push("Show later", "H", Delay(100), false);
                    p.push(
                        "Reset timing",
                        format!("{:+} ms", self.player.delay()),
                        Delay(0),
                        false,
                    )
                }
                if p.rows.is_empty() {
                    p.push("No tracks available", "", Empty, false)
                }
            }
            Page::Browse(mode) => p.browse(mode),
        }
    }
    pub unsafe fn activate(&mut self, i: usize, select: bool) {
        let Some(r) = self.panel.rows.get(i) else {
            return;
        };
        let cmd = r.cmd.clone();
        let page = self.panel.page;
        match cmd {
            Cmd::Update(op) => self.update_action(op),
            Cmd::Component(k, remove) => self.start_component(k, remove),
            Cmd::Configure(c) => self.configure(c, i),
            Cmd::Device(id) => {
                self.player.device(&id);
                self.panel.dismiss()
            }
            Cmd::Do(f) => self.feature(f),
            Cmd::Path(path) => {
                let Page::Browse(mode) = page else { return };
                if path.is_dir() {
                    self.panel.dir = path;
                    self.page(page);
                    return;
                }
                if select && matches!(mode, Open | Add | Import) {
                    let sel = &mut self.panel.selected;
                    if let Some(idx) = sel.iter().position(|p| p == &path) {
                        sel.remove(idx);
                    } else {
                        sel.push(path.clone())
                    }
                    self.page(page);
                    let n = self
                        .panel
                        .rows
                        .iter()
                        .position(|r| matches!(&r.cmd,Cmd::Path(p) if *p==path))
                        .unwrap_or(i);
                    self.panel.focus(n);
                    return;
                }
                let mut paths = std::mem::take(&mut self.panel.selected);
                if !paths.contains(&path) {
                    paths.push(path)
                }
                self.accept(mode, paths)
            }
            Cmd::Use => {
                if let Page::Browse(mode) = page {
                    let paths = if matches!(mode, Folder | CollectFiles) {
                        vec![self.panel.dir.clone()]
                    } else {
                        std::mem::take(&mut self.panel.selected)
                    };
                    self.accept(mode, paths)
                }
            }
            Cmd::Drives => {
                self.panel.dir.clear();
                self.page(page)
            }
            Cmd::Tool(t) => {
                self.tool(t);
                if self.panel.open() {
                    self.page(page);
                    self.panel.focus(i)
                }
            }
            Cmd::Go(action) => {
                self.panel.dismiss();
                self.act(action)
            }
            Cmd::Chapter(t) => {
                self.panel.dismiss();
                self.seek_source(t)
            }
            Cmd::Rate(n) => {
                self.panel.dismiss();
                self.set_rate(n)
            }
            Cmd::Sidecar(path) => {
                self.panel.dismiss();
                self.load_sub(path)
            }
            Cmd::PageLink(p) => self.page(p),
            Cmd::Palette(n) => {
                self.settings.library.theme = n;
                if !self.smoke {
                    self.settings.save()
                }
                if page == Page::Picker {
                    self.page(Page::Welcome(true));
                    return;
                }
                self.page(page);
                self.panel.focus(i)
            }
            Cmd::Forget => {
                self.settings.forget();
                if !self.smoke {
                    self.settings.save()
                }
                self.panel.dismiss();
                self.note("History cleared")
            }
            Cmd::EndTimer => {
                self.panel.dismiss();
                if self.active {
                    self.sleep = Option::None;
                    self.sleep_at_end = true;
                    self.note("Stopping after this file")
                } else {
                    self.note("Playback ended")
                }
            }
            Cmd::SaveMix if !self.settings.library.mix.is_empty() => self.page(Page::ReplaceMix),
            Cmd::SaveMix | Cmd::ConfirmMix => {
                if self.queue.is_empty() || self.settings.library.no_history {
                    return;
                }
                self.settings.library.mix = self.queue.clone();
                self.settings.library.mix_index = self.index;
                self.checkpoint();
                self.page(Page::Queue);
                self.panel.focus(self.queue.len() + 1);
                self.panel.foot = "Mixtape saved".into();
            }
            Cmd::LoadMix => {
                let Some((queue, index)) = self.settings.library.restore_mix(Path::is_file) else {
                    self.panel.foot = "Mixtape files unavailable".into();
                    return;
                };
                let skipped = self.settings.library.mix.len() - queue.len();
                self.panel.dismiss();
                self.checkpoint();
                self.active = false;
                self.sleep_at_end = false;
                self.queue = queue;
                self.play(index);
                if skipped > 0 {
                    self.note(&format!("Skipped {skipped} missing files"))
                }
            }
            Cmd::Timer(minutes) => {
                self.sleep_at_end = false;
                self.panel.dismiss();
                self.sleep = (minutes > 0)
                    .then(|| Instant::now() + std::time::Duration::from_secs(minutes * 60));
                self.note(if minutes == 0 {
                    "Sleep timer off"
                } else {
                    "Sleep timer on"
                })
            }
            Cmd::RecentFile(f) => {
                if select {
                    if !self.settings.library.pin(&f) {
                        self.panel.foot = "Up to 12 pinned tapes".into();
                        return;
                    }
                    if !self.smoke {
                        self.settings.save()
                    }
                    self.page(page);
                    if let Some(idx) = self.settings.library.recent.iter().position(|q| q == &f) {
                        self.panel.focus(idx);
                    }
                } else if f.is_file() {
                    self.load(vec![f])
                } else {
                    self.panel.foot = "File unavailable   Del: forget".into()
                }
            }
            Cmd::Bind(k) => {
                if k == 0 {
                    self.settings.library.bindings.clear();
                    if !self.smoke {
                        self.settings.save()
                    }
                    self.page(page)
                } else {
                    self.panel.binding = Some(k);
                    self.panel.foot = "Press A-Z   Esc: cancel".into();
                    self.panel.focus(i)
                }
            }
            Cmd::Track(sub, id) => {
                if sub {
                    self.end_study()
                }
                self.panel.dismiss();
                if !self.player.select(sub, id) {
                    self.note("Track unavailable")
                } else if !self.settings.library.no_history {
                    let path = self.queue[self.index].clone();
                    let l = &mut self.settings.library;
                    l.tracks.retain(|(p, t, _)| *p != path || *t != sub);
                    l.tracks.push((path, sub, id));
                }
            }
            Cmd::Delay(n) => {
                self.adjust_delay(n);
                self.page(page);
                self.panel.focus(i)
            }
            Cmd::Toggle(n) => {
                let s = &mut self.settings;
                let flag = match n {
                    0 => &mut s.no_next,
                    1 => &mut s.no_resume,
                    2 => &mut s.repeat,
                    3 => &mut s.library.no_series,
                    4 => &mut s.library.no_match,
                    5 => &mut s.library.no_history,
                    6 => &mut s.library.no_gestures,
                    _ => &mut s.library.intermission,
                };
                *flag = !*flag;
                if !self.smoke {
                    s.save()
                }
                self.page(page);
                self.panel.focus(i)
            }
            Cmd::Jump(n) => {
                self.panel.dismiss();
                self.play(n)
            }
            Cmd::Empty => {}
        }
    }
    fn accept(&mut self, mode: Act, paths: Vec<PathBuf>) {
        self.panel.dismiss();
        if mode == CollectFiles {
            let ar = &mut self.settings.library.archive;
            for path in files(paths) {
                if !ar.added.contains(&path) {
                    ar.added.push(path)
                }
            }
            self.persist();
            unsafe { self.feature(Feature::Show(Tab::Collection)) }
        } else if mode == Import {
            self.editor.import(paths)
        } else if mode == Add && !self.queue.is_empty() {
            let new = files(paths);
            self.queue.extend(new);
            unsafe { self.page(Page::Queue) }
        } else {
            self.load(paths)
        }
    }
    pub fn adjust_delay(&mut self, step: i64) {
        if !self.active {
            return;
        }
        let t = if step == 0 {
            0
        } else {
            self.player.delay() + step
        };
        if self.player.set_delay(t) {
            self.note(&format!("Subtitles {t:+} ms"))
        } else {
            self.note("Timing unavailable")
        }
    }
    pub fn set_rate(&mut self, n: usize) {
        self.rate = n;
        self.player.speed(RATES[n]);
        self.note(&format!("Speed {}x", RATES[n]))
    }
    pub unsafe fn panel_key(&mut self, k: u32, ctrl: bool) {
        if self.plus_key(k, ctrl) {
            return;
        }
        let i = self.panel.pos;
        let page = self.panel.page;
        let count = self.panel.count.max(1);
        if let Page::Classic(id) = page {
            if !ctrl && matches!(k, 37 | 39) {
                let len = menus::LABELS.len();
                self.act(Classic((id + if k == 37 { len - 1 } else { 1 }) % len));
                return;
            }
        }
        if !ctrl && page == Page::Menu && (65..=90).contains(&k) {
            if let Some(n) = self
                .panel
                .rows
                .iter()
                .position(|r| r.hint.as_bytes() == [k as u8])
            {
                self.activate(n, false)
            }
            return;
        }
        if let Some(cmd) = self.panel.binding {
            if (65..=90).contains(&k) {
                self.settings.library.bind(cmd, k);
                if !self.smoke {
                    self.settings.save()
                }
            }
            if (65..=90).contains(&k) || k == 27 {
                self.page(page);
                self.panel.focus(i)
            }
            return;
        }
        if page == Page::Shelf && k == 46 && self.panel.search.is_none() {
            let Some(Cmd::RecentFile(f)) = self.panel.rows.get(i).map(|r| r.cmd.clone()) else {
                return;
            };
            self.settings.library.recent.retain(|q| q != &f);
            self.settings.library.pins.retain(|q| q != &f);
            self.settings.record(&f, 0, 0);
            self.settings.library.tracks.retain(|(p, _, _)| *p != f);
            self.settings.library.external.retain(|(p, _)| *p != f);
            if !self.smoke {
                self.settings.save()
            }
            self.page(page);
            self.panel.focus(i);
            return;
        }
        if ctrl && k == 70 && matches!(page, Page::Queue | Page::Shelf | Page::Browse(_)) {
            self.panel.search = Some(String::new());
            self.panel.found = true;
            self.hover = None;
            return;
        }
        if self.panel.search.is_some() {
            match k {
                27 => self.panel.search = Option::None,
                8 => {
                    if let Some(q) = self.panel.search.as_mut() {
                        q.pop();
                    }
                    self.panel.find(false)
                }
                114 | 40 => self.panel.find(true),
                13 if self.panel.found => self.activate(i, false),
                _ => {}
            }
            return;
        }
        match k {
            27 if page == Page::Picker => self.page(Page::Welcome(true)),
            27 if page == Page::ReplaceMix => self.page(Page::Queue),
            27 => self.panel.dismiss(),
            83 | 82 if ctrl && page == Page::Queue => {
                if let Some(row) =
                    self.panel.rows.iter().position(|r| {
                        matches!((&r.cmd, k), (Cmd::SaveMix, 83) | (Cmd::LoadMix, 82))
                    })
                {
                    self.activate(row, false)
                }
            }
            79 if ctrl => self.act(if GetKeyState(16) < 0 { Folder } else { Open }),
            112 => self.act(Help),
            188 => self.act(Prefs),
            76 if !ctrl && page == Page::Menu => self.act(List),
            65 if page == Page::Menu => self.act(Audio),
            86 if page == Page::Menu => self.act(Sub),
            70 if page == Page::Menu => self.act(Full),
            71 | 72 if page == Page::Tracks(true) => {
                self.adjust_delay(if k == 71 { -100 } else { 100 });
                self.page(page);
                self.panel.focus(i)
            }
            13 if !self.panel.selected.is_empty() && matches!(page, Page::Browse(_)) => {
                if let Page::Browse(mode) = page {
                    let paths = std::mem::take(&mut self.panel.selected);
                    self.accept(mode, paths)
                }
            }
            38 | 40 | 46
                if page == Page::Queue && i > 0 && (ctrl || k == 46) && i <= self.queue.len() =>
            {
                let n = i - 1;
                if k == 46 {
                    if n == self.index {
                        self.sleep_at_end = false;
                        self.checkpoint();
                        self.retire();
                        self.active = false;
                    }
                    self.queue.remove(n);
                    if n < self.index || self.index == self.queue.len() {
                        self.index = self.index.saturating_sub(1)
                    }
                    let title = self
                        .queue
                        .get(self.index)
                        .map(|p| title(p))
                        .unwrap_or_else(|| "Kittix".into());
                    SetWindowTextW(self.win, wide(&title).as_ptr());
                    self.page(page);
                    self.panel.focus(i)
                } else {
                    let m = if k == 38 {
                        n.saturating_sub(1)
                    } else {
                        (n + 1).min(self.queue.len() - 1)
                    };
                    self.queue.swap(n, m);
                    if self.index == n {
                        self.index = m
                    } else if self.index == m {
                        self.index = n
                    }
                    self.page(page);
                    self.panel.focus(m + 1)
                }
            }
            38 => self.panel.focus(i.saturating_sub(1)),
            40 | 9 => self.panel.focus(i + 1),
            33 => self.panel.focus(i.saturating_sub(count)),
            34 => self.panel.focus(i + count),
            36 => self.panel.focus(0),
            35 => self.panel.focus(usize::MAX),
            8 if matches!(page, Page::Browse(_)) => {
                self.panel.dir = self
                    .panel
                    .dir
                    .parent()
                    .map(Path::to_owned)
                    .unwrap_or_default();
                self.page(page)
            }
            8 | 37 => self.page(Page::Menu),
            13 | 32 | 39 => self.activate(i, k == 32),
            76 if ctrl => self.act(Add),
            65..=90 if matches!(page, Page::Browse(_)) => {
                let n = self.panel.rows.len();
                for j in 1..=n {
                    let idx = (i + j) % n;
                    if self.panel.rows[idx]
                        .name
                        .to_ascii_uppercase()
                        .starts_with(k as u8 as char)
                    {
                        self.panel.focus(idx);
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolling_clamps_at_both_ends() {
        let mut p = Panel {
            count: 4,
            ..Panel::default()
        };
        for i in 0..10 {
            p.push(i.to_string(), "", Cmd::Empty, false)
        }
        p.focus(usize::MAX);
        assert_eq!((p.pos, p.offset), (9, 6));
        p.focus(2);
        assert_eq!((p.pos, p.offset), (2, 2));
        p.focus(0);
        assert_eq!(p.offset, 0)
    }
    #[test]
    fn dismiss_clears_pending_selection() {
        let mut p = Panel {
            page: Page::Browse(Open),
            selected: vec!["ep1.mp4".into()],
            ..Panel::default()
        };
        p.dismiss();
        assert!(!p.open() && p.selected.is_empty())
    }
}
