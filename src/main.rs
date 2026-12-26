#![windows_subsystem = "windows"]
mod addons;
mod associations;
mod capture;
mod clips;
mod collection;
mod components;
mod defaults;
mod dialogue;
mod extras;
mod formats;
mod glyph;
mod logo;
mod menus;
mod pixel;
mod plus_menu;
mod updates;
mod welcome;
use extras::{Feature, Tab};
mod edit;
#[cfg(test)]
mod edit_tests;
mod render;
use edit::Op;
mod tools;
use tools::Tool;
mod panel;
mod settings;
#[cfg(test)]
mod window_tests;
use panel::{Page, Panel};

mod library;
mod media;
mod player;
mod series;
mod thumb;
mod ui;
use media::*;
use player::Player;
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::null_mut,
    time::Instant,
};
use ui::*;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Open,
    Folder,
    Prev,
    Back,
    Play,
    Forward,
    Next,
    Stop,
    Vol,
    Mute,
    Seek,
    Full,
    List,
    Sub,
    Audio,

    Min,
    Max,
    Close,
    Classic(usize),
    BarMenu,
    Row(usize),
    Dismiss,
    Find,
    Inside,
    Add,
    VideoOptions,
    SubStyle,
    UseTool(Tool),
    Themes,
    Recent,
    Keys,
    Sleep,
    Tools,
    Plus(Feature),
    CollectFiles,
    Advanced,
    Quick,
    Import,
    Edit(Op),
    Record,
    Reverse,
    Step,
    LoopPoint,
    Chapters,
    Speed,
    Prefs,
    Help,
    External,
    More,
    None,
}
use Act::*;
struct App {
    addons: addons::Manager,
    updates: updates::Updates,
    plus: extras::Plus,
    capture: capture::Capture,
    editor: edit::Editor,
    view: tools::View,
    panel: Panel,
    clip: Option<[i32; 18]>,
    was_max: bool,
    win: HWND,
    screen: HWND,
    player: Player,
    queue: Vec<PathBuf>,
    index: usize,
    active: bool,
    volume: i32,
    muted: bool,
    loop_a: Option<i64>,
    loop_b: Option<i64>,
    chapters: Vec<(i64, String)>,
    rate: usize,
    full: bool,
    old: RECT,
    hits: Vec<(RECT, Act)>,
    hover: Act,
    pressed: Act,
    preview: i64,
    thumbs: thumb::Thumbs,
    intermission: Option<Instant>,
    sleep: Option<Instant>,
    sleep_at_end: bool,
    gesture: Option<(i32, i32)>,
    pointer_x: i32,
    tick: u32,
    message: String,
    shown: Instant,
    last_mouse: Instant,
    loaded: bool,
    settings: settings::Settings,
    cursor: (i32, i32),
    smoke: bool,
    closing: bool,
    switched: Instant,
    used: bool,
}
thread_local! {static MINI:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
const RATES: [f32; 6] = [1., 1.25, 1.5, 2., 0.5, 0.75];
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(Option::None)};}
impl App {
    fn note(&mut self, s: &str) {
        self.message = s.to_owned();
        self.shown = Instant::now()
    }
    fn hit(&self, x: i32, y: i32) -> Act {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
            .map(|p| p.1)
            .unwrap_or(None)
    }
    fn checkpoint(&mut self) {
        if self.smoke {
            return;
        }
        self.settings.volume = self.volume;
        if self.active
            && self.loaded
            && !self.settings.library.no_history
            && self
                .settings
                .library
                .recent
                .contains(&self.queue[self.index])
        {
            if let Some(p) = self.queue.get(self.index) {
                self.settings
                    .record(p, self.player.time(), self.player.length())
            }
        }
        self.settings.save()
    }
    fn retire(&mut self) {
        self.release_space();
        self.plus.dialogue = Default::default();
        self.plus.sidecar = Option::None;
        self.plus.undo = Option::None;
        if matches!(
            self.panel.page,
            Page::Plus(Tab::Search | Tab::Study | Tab::Sources(_))
        ) {
            self.panel.dismiss()
        }
        self.capture.reset();
        if !self.used {
            return;
        }
        self.player.collect();
        unsafe {
            let next = video_surface(self.win);
            if self.player.handoff(self.screen, next) {
                ShowWindow(self.screen, SW_HIDE);
                self.screen = next;
                self.clip = Option::None;
            } else {
                // Bound native decoders during extreme bursts or resource exhaustion.
                if !next.is_null() {
                    DestroyWindow(next);
                }
                self.player.stop();
            }
        }
        self.active = false;
        self.thumbs = Default::default();
        self.loop_a = Option::None;
        self.loop_b = Option::None;
        self.chapters.clear();
        self.used = false;
        self.loaded = false;
    }
    fn play(&mut self, n: usize) {
        self.play_rotated(n, 0)
    }
    fn play_rotated(&mut self, n: usize, rotation: usize) {
        self.intermission = Option::None;
        self.switched = Instant::now();
        if n >= self.queue.len() {
            return;
        }
        if self.active {
            self.checkpoint()
        }
        if self.index != n {
            self.sleep_at_end = false;
        }
        self.retire();
        if let Some(p) = self.queue.get(n) {
            self.index = n;
            unsafe {
                SetWindowTextW(self.win, wide(&title(p)).as_ptr());
            }
            self.loaded = false;
            self.preview = -1;
            self.used = true;
            self.view.rotation = rotation;
            self.view.reload = Option::None;
            self.active = self.player.open(p, rotation, &self.settings.prefs).is_ok();
            self.message.clear();
            if self.panel.page == Page::Queue {
                unsafe { self.page(Page::Queue) }
            }
            if !self.active {
                self.note("Could not open this file")
            }
        }
    }
    fn load(&mut self, paths: Vec<PathBuf>) {
        self.panel.dismiss();
        if paths.len() == 1 && subtitle(&paths[0]) {
            self.load_sub(paths[0].clone());
            return;
        }
        let single = paths.len() == 1 && paths[0].is_file();
        let mut q = files(paths);
        let mut selected = 0;
        if single && !self.settings.library.no_series && q.len() == 1 {
            if let Some((episodes, i)) = series::episodes(&q[0]) {
                q = episodes;
                selected = i;
            }
        }
        if q.is_empty() {
            self.note("No playable files found");
            return;
        }
        self.checkpoint();
        self.active = false;
        self.sleep_at_end = false;
        self.queue = q;
        self.play(selected)
    }
    fn volume(&mut self, v: i32) {
        self.volume = v.clamp(0, 100);
        self.muted = false;
        self.player.volume(self.volume)
    }
    unsafe fn toggle(&mut self) {
        if self.view.mini {
            self.mini()
        }
        self.panel.dismiss();
        if !self.full {
            self.was_max = IsZoomed(self.win) != 0;
            if self.was_max {
                ShowWindow(self.win, SW_RESTORE);
            }
        }
        self.full = !self.full;
        SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
        self.last_mouse = Instant::now();
        let mut r = self.old;
        if self.full {
            GetWindowRect(self.win, &mut self.old);
            let mut m: MONITORINFO = zeroed();
            m.cbSize = size_of::<MONITORINFO>() as _;
            GetMonitorInfoW(
                MonitorFromWindow(self.win, MONITOR_DEFAULTTONEAREST),
                &mut m,
            );
            r = m.rcMonitor;
        }
        SetWindowLongW(
            self.win,
            GWL_STYLE,
            ((if self.full {
                WS_POPUP
            } else {
                WS_OVERLAPPEDWINDOW
            }) | WS_VISIBLE
                | WS_CLIPCHILDREN) as _,
        );
        SetWindowPos(
            self.win,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_FRAMECHANGED | SWP_NOZORDER,
        );
        if !self.full && self.was_max {
            ShowWindow(self.win, SW_MAXIMIZE);
        }
    }
    unsafe fn act(&mut self, a: Act) {
        if matches!(a, Quick | Import | Record | Reverse | UseTool(Tool::Shot))
            && !(a == Quick && self.editor.open)
            && self.offer_tools(a)
        {
            return;
        }
        match a {
            Min => {
                PostMessageW(self.win, WM_SYSCOMMAND, SC_MINIMIZE as usize, 0);
            }
            Max => {
                PostMessageW(
                    self.win,
                    WM_SYSCOMMAND,
                    if IsZoomed(self.win) != 0 {
                        SC_RESTORE
                    } else {
                        SC_MAXIMIZE
                    } as usize,
                    0,
                );
            }
            Close => {
                PostMessageW(self.win, WM_CLOSE, 0, 0);
            }
            Classic(i) => {
                if self.panel.page == Page::Classic(i) {
                    self.panel.dismiss()
                } else {
                    let anchor = self
                        .hits
                        .iter()
                        .find(|(_, act)| *act == a)
                        .map(|(r, _)| (r.left, r.bottom));
                    self.page(Page::Classic(i));
                    self.panel.anchor = anchor;
                }
            }
            BarMenu => {
                self.page(Page::Menu);
                self.panel.anchor = Some((5, HEAD + 2))
            }
            Inside => {}
            Dismiss => self.panel.dismiss(),
            Find => self.panel_key(70, true),
            Row(i) => self.activate(i, GetKeyState(17) < 0),
            Plus(f) => self.feature(f),
            Open | Folder | Add | Import | External | CollectFiles => {
                if let Some(dir) = self.queue.get(self.index).and_then(|p| p.parent()) {
                    self.panel.dir = dir.to_owned()
                }
                self.panel.selected.clear();
                self.page(Page::Browse(if a == External { Sub } else { a }))
            }
            More => self.page(Page::Menu),
            List => self.page(Page::Queue),
            Audio | Sub => self.page(Page::Tracks(a == Sub)),
            Themes => self.page(Page::Themes),
            Recent => self.page(Page::Shelf),
            Keys => self.page(Page::Keys),
            Sleep => self.page(Page::Sleep),
            VideoOptions => self.page(Page::Video),
            SubStyle => self.page(Page::Style),
            UseTool(t) => self.tool(t),
            Tools => self.page(Page::Tools),
            Edit(op) => {
                if matches!(
                    op,
                    Op::Split | Op::In | Op::Out | Op::Text | Op::Delete | Op::Clear
                ) && self.active
                    && self.player.state() == 3
                {
                    self.player.pause()
                }
                self.editor.action(op, self.smoke);
                if matches!(op, Op::Delete | Op::Undo | Op::In | Op::Out) {
                    self.show_source()
                }
            }
            Quick => {
                if self.view.mini {
                    self.mini()
                }
                self.editor.open = !self.editor.open;
                self.capture.height = if self.capture.open { 30 } else { 0 };
                self.editor.draft = Option::None;
                self.editor.drag = Option::None;
                if self.editor.open && self.active && self.player.video() {
                    if self.player.state() == 3 {
                        self.player.pause()
                    }
                    let e = &mut self.editor;
                    if e.seq.clips.is_empty()
                        && self.player.length() >= 100
                        && e.importing.is_none()
                    {
                        e.seq.clips.push(edit::Clip {
                            path: self.queue[self.index].clone(),
                            start: 0,
                            end: self.player.length(),
                        });
                        e.seq.at = self.player.time().clamp(0, self.player.length());
                    }
                }
                self.last_mouse = Instant::now();
                SetTimer(self.win, 2, 16, Option::None);
            }
            Advanced => {
                if self.view.mini {
                    self.mini()
                }
                if self.editor.open {
                    self.act(Quick);
                }
                self.capture.open = !self.capture.open;
                self.last_mouse = Instant::now();
                SetTimer(self.win, 2, 16, Option::None);
            }
            Record | Step | Reverse => self.capture_action(a),
            LoopPoint if self.active => {
                let now = self.capture.cursor.unwrap_or_else(|| self.player.time());
                match (self.loop_a, self.loop_b) {
                    (Some(_), Some(_)) => {
                        self.loop_a = Option::None;
                        self.loop_b = Option::None;
                        self.note("Loop off")
                    }
                    (Some(t), _) if now >= t + 300 => {
                        self.loop_b = Some(now);
                        self.player.seek(t);
                        self.note("A-B loop on")
                    }
                    _ => {
                        self.loop_a = Some(now);
                        self.note("A set. Press B for end")
                    }
                }
            }
            Chapters => self.page(Page::Chapters),
            Speed => self.page(Page::Speed),
            Prefs => self.page(Page::Settings),
            Help => self.page(Page::Help),
            Play if self.editor.open && !self.editor.seq.clips.is_empty() => {
                if self.active && self.player.state() == 3 {
                    self.player.pause()
                } else {
                    let s = &mut self.editor.seq;
                    if s.at >= s.total() {
                        s.at = 0;
                        s.selected = 0
                    }
                    self.editor.status.clear();
                    self.preview_cut(true)
                }
            }
            Play if self.queue.is_empty() => self.act(Open),
            Play if self.active => self.player.pause(),
            Play => self.play(self.index),
            Stop => {
                self.sleep_at_end = false;
                self.checkpoint();
                self.retire();
                self.active = false
            }
            Prev => self.play(self.index.saturating_sub(1)),
            Next => self.play(self.index + 1),
            Back => self.seek_source(self.player.time() - 5000),
            Forward => self.seek_source(self.player.time() + 5000),
            Mute => {
                self.muted = !self.muted;
                self.player.volume(if self.muted { 0 } else { self.volume })
            }
            Full => self.toggle(),

            _ => {}
        }
    }
    unsafe fn cursor_client(&self) -> (i32, i32) {
        let mut p = POINT {
            x: self.cursor.0,
            y: self.cursor.1,
        };
        ScreenToClient(self.win, &mut p);
        (p.x, p.y)
    }
    fn idle_fullscreen(&self) -> bool {
        self.full
            && !self.settings.library.keep_controls
            && self.active
            && !self.editor.open
            && !self.panel.open()
            && self.pressed == None
            && self.gesture.is_none()
            && self.last_mouse.elapsed().as_millis() >= 2200
            && self.player.video()
    }
    fn hover_second(&self, w: i32) -> i64 {
        let len = self.player.length();
        let (x, width) = control_span(w, self.full);
        let span = (width - 24).max(1);
        let at = (self.pointer_x - x - 12).clamp(0, span) as i64 * len / i64::from(span);
        at.min((len - 100).max(0)) / 1000
    }
    fn drag(&mut self, x: i32) {
        if let Some(&(r, a)) = self.hits.iter().find(|(_, a)| *a == self.pressed) {
            let ratio = ((x - r.left) as f64 / (r.right - r.left).max(1) as f64).clamp(0., 1.);
            if a == Vol {
                self.volume((ratio * 100.) as i32)
            } else if a == Seek {
                self.preview = (ratio * self.player.length() as f64) as i64
            }
        }
    }
    unsafe fn update(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        self.poll_updates();
        self.poll_addons();
        self.tick_plus();
        self.poll_capture();
        if let Some(msg) = self.editor.poll() {
            if self.panel.page == Page::Plus(Tab::Clips) {
                self.page(self.panel.page)
            }
            self.note(&msg)
        }
        if self.active && self.hover == Seek && self.player.video() && !self.panel.open() {
            let mut area = zeroed();
            GetClientRect(self.win, &mut area);
            if area.right > 24 {
                self.thumbs
                    .poll(&self.queue[self.index], self.hover_second(area.right));
            }
        }
        if self.sleep.is_some_and(|t| Instant::now() >= t) {
            self.sleep = Option::None;
            if self.intermission.take().is_some() && self.panel.page == Page::Intermission {
                self.panel.dismiss();
            }
            if self.active && self.player.state() == 6 {
                self.checkpoint();
                self.active = false;
            } else if self.player.state() == 3 {
                self.player.pause();
            }
            self.note("Sleep timer finished");
        }
        if let Some(due) = self.intermission {
            if self.panel.page != Page::Intermission {
                self.intermission = Option::None;
            } else if Instant::now() >= due {
                self.panel.dismiss();
                self.play(self.index + 1);
                return;
            } else {
                self.panel.foot = format!(
                    "Playing in {}s   Esc to cancel",
                    due.saturating_duration_since(Instant::now())
                        .as_millis()
                        .div_ceil(1000)
                )
            }
        }
        let state = self.player.state();
        if self.advance_edit(state) {
            return;
        }
        if state == 3 {
            if let (Some(start), Some(end)) = (self.loop_a, self.loop_b) {
                if self.player.time() >= end {
                    self.player.seek(start)
                }
            }
        }
        if self.active
            && state == 3
            && (!self.loaded || self.chapters.is_empty() && self.tick.is_multiple_of(25))
        {
            self.chapters = self.player.chapters();
        }
        if self.active {
            match state {
                3 if !self.loaded => {
                    self.player.volume(if self.muted { 0 } else { self.volume });
                    self.player.speed(RATES[self.rate]);
                    self.loaded = true;
                    if !self.smoke {
                        self.settings.library.visit(self.queue[self.index].clone());
                        self.settings.save();
                    }
                    self.restore_tracks();
                    if self.smoke {
                        use std::io::Write;
                        if let Ok(mut log) = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open("smoke.log")
                        {
                            let _ = writeln!(
                                log,
                                "playing queue={} request_to_play_ms={}",
                                self.index,
                                self.switched.elapsed().as_millis()
                            );
                        }
                    }
                    self.update_view();
                    if let Some((pos, paused)) = self.view.reload.take() {
                        self.player.seek(pos);
                        if paused {
                            self.player.pause()
                        }
                        return;
                    }
                    let t = self.settings.resume(&self.queue[self.index]);
                    if !self.settings.no_resume
                        && !self.smoke
                        && t > 0
                        && t < self.player.length() - 30000
                    {
                        let t = if self.settings.library.exact_resume {
                            t
                        } else {
                            (t - 5000).max(0)
                        };
                        self.player.seek(t);
                        self.note(&format!("Resumed at {}", clock(t)));
                    }
                }
                6 => {
                    if !self.smoke && !self.settings.library.no_history {
                        let f = self.queue[self.index].clone();
                        let watched = &mut self.settings.library.archive.watched;
                        if !watched.contains(&f) {
                            watched.push(f)
                        }
                    }
                    self.checkpoint();
                    self.active = false;
                    if matches!(self.panel.page, Page::Tracks(_)) {
                        self.panel.dismiss()
                    }
                    if std::mem::take(&mut self.sleep_at_end) {
                        self.note("Sleep timer finished")
                    } else if self.settings.repeat {
                        self.play(self.index)
                    } else if !self.settings.no_next && self.index + 1 < self.queue.len() {
                        if self.settings.library.intermission && !self.smoke {
                            if self.view.mini {
                                self.mini()
                            }
                            self.intermission =
                                Some(Instant::now() + std::time::Duration::from_secs(8));
                            self.page(Page::Intermission)
                        } else {
                            self.play(self.index + 1)
                        }
                    } else {
                        self.note("Screening complete")
                    }
                }
                7 => {
                    self.active = false;
                    self.note("Playback failed. Try another file.")
                }
                _ => {}
            }
        }
        if self.smoke {
            if self.queue.is_empty() && self.tick == 14 {
                self.act(Prefs);
                self.panel.pos = self
                    .panel
                    .rows
                    .iter()
                    .position(|r| matches!(r.cmd, panel::Cmd::Toggle(0)))
                    .unwrap();
                let before = self.settings.no_next;
                self.panel_key(13, false);
                assert_ne!(self.settings.no_next, before);
                self.panel_key(13, false);
                assert_eq!(self.settings.no_next, before);
                self.panel_key(27, false);
                assert!(!self.panel.open());
            }
            if self.tick == 20 || self.tick == 46 {
                self.toggle();
            }
            if self.tick == 22 {
                self.player.seek(6000)
            }
            if self.tick == 35 {
                self.player.pause()
            }
            if self.tick == 42 {
                self.player.pause()
            }
            if [15, 32, 40, 50].contains(&self.tick) {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("smoke.log")
                {
                    let _ = writeln!(
                        f,
                        "tick={} state={} video={} time={} duration={} subs={:?} audio={:?} full={}",
                        self.tick,
                        state,
                        self.player.video(),
                        self.player.time(),
                        self.player.length(),
                        self.player.tracks(true),self.player.tracks(false),self.full
                    );
                }
            }
            if self.queue.len() > 1 {
                match self.tick {
                    51 => {
                        let original = self.queue[self.index].clone();
                        self.act(List);
                        self.panel_key(40, true);
                        assert_eq!(self.queue[self.index], original);
                        self.panel_key(38, true);
                        self.panel.dismiss();
                        self.act(Audio);
                        if let Some(i) = self
                            .panel
                            .rows
                            .iter()
                            .rposition(|r| matches!(r.cmd,panel::Cmd::Track(false,id) if id>=0))
                        {
                            self.activate(i, false)
                        }
                        self.panel.dismiss();
                        self.act(Sub);
                        if let Some(i) = self
                            .panel
                            .rows
                            .iter()
                            .position(|r| matches!(r.cmd, panel::Cmd::Track(true, -1)))
                        {
                            self.activate(i, false)
                        }
                        self.panel.dismiss();
                        self.adjust_delay(100);
                    }
                    55 => {
                        self.settings.no_next = false;
                        self.settings.repeat = false;
                        self.player.seek((self.player.length() - 850).max(0));
                    }
                    76 => self.act(Prev),
                    83 => self.act(Next),
                    _ => {}
                }
                if [55, 75, 82, 90].contains(&self.tick) {
                    use std::io::Write;
                    if let Ok(mut file) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open("smoke.log")
                    {
                        let _ = writeln!(
                            file,
                            "tick={} queue={} state={} audio={} subtitle={} delay={}",
                            self.tick,
                            self.index,
                            self.player.state(),
                            self.player.tracks(false).0,
                            self.player.tracks(true).0,
                            self.player.delay()
                        );
                    }
                }
                if self.tick < 91 {
                    return;
                }
            }
            if self.tick >= 51 {
                PostMessageW(self.win, WM_CLOSE, 0, 0);
            }
        }
    }
}
unsafe extern "system" fn window(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == WM_WINDOWPOSCHANGING {
        let pos = &mut *(lp as *mut WINDOWPOS);
        if pos.flags & SWP_NOSIZE == 0 {
            pos.flags |= SWP_NOCOPYBITS;
        }
    }
    if matches!(msg, WM_SIZE | WM_EXITSIZEMOVE) {
        if IsIconic(hwnd) == 0 {
            // Don't dispatch nested paint while a fullscreen transition owns App.
            let ready = APP.with(|s| s.try_borrow().is_ok_and(|a| a.is_some()));
            InvalidateRect(hwnd, null_mut(), 0);
            if ready {
                UpdateWindow(hwnd);
            }
        }
        return 0;
    }
    if msg == WM_NCACTIVATE {
        return 1;
    }
    if msg == WM_NCPAINT {
        return 0;
    }
    if msg == WM_NCCALCSIZE {
        return 0;
    }
    if msg == WM_NCHITTEST {
        if APP.with(|cell| {
            cell.try_borrow()
                .ok()
                .is_some_and(|a| a.as_ref().is_some_and(|a| a.view.mini))
        }) {
            let mut pt = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut pt);
            if pt.y >= client_height(hwnd) - BAR
                && APP.with(|c| {
                    c.try_borrow()
                        .ok()
                        .is_some_and(|v| v.as_ref().is_some_and(|a| !a.player.video()))
                })
            {
                return HTCLIENT as isize;
            }
            return HTCAPTION as isize;
        }
        if GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION == 0 {
            return HTCLIENT as isize;
        }
        let mut p = POINT {
            x: lp as i16 as i32,
            y: (lp >> 16) as i16 as i32,
        };
        ScreenToClient(hwnd, &mut p);
        let mut r = zeroed();
        GetClientRect(hwnd, &mut r);
        let grip = if IsZoomed(hwnd) != 0 { 0 } else { 4 };
        let l = p.x < grip;
        let t = p.y < grip;
        let b = p.y >= r.bottom - grip;
        let right = p.x >= r.right - grip;
        return (if l && t {
            HTTOPLEFT
        } else if right && t {
            HTTOPRIGHT
        } else if l && b {
            HTBOTTOMLEFT
        } else if right && b {
            HTBOTTOMRIGHT
        } else if l {
            HTLEFT
        } else if right {
            HTRIGHT
        } else if t {
            HTTOP
        } else if b {
            HTBOTTOM
        } else if p.y < HEAD && p.x > 35 && p.x < r.right - 90 {
            HTCAPTION
        } else {
            HTCLIENT
        }) as isize;
    }
    if matches!(msg, WM_NCLBUTTONDBLCLK | WM_NCRBUTTONUP)
        && APP.with(|cell| {
            cell.try_borrow()
                .ok()
                .is_some_and(|a| a.as_ref().is_some_and(|a| a.view.mini))
        })
    {
        PostMessageW(hwnd, WM_KEYDOWN, 73, 0);
        return 0;
    }
    if msg == WM_NCRBUTTONUP || msg == WM_CONTEXTMENU {
        PostMessageW(hwnd, WM_APP + 1, 0, 0);
        return 0;
    }
    if msg == WM_NCLBUTTONDOWN || msg == WM_NCLBUTTONDBLCLK || msg == WM_SYSCOMMAND {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == WM_GETMINMAXINFO {
        let info = &mut *(lp as *mut MINMAXINFO);
        info.ptMinTrackSize = if MINI.with(|m| m.get()) {
            POINT { x: 320, y: 180 }
        } else {
            POINT { x: 492, y: 300 }
        };
        let mut m: MONITORINFO = zeroed();
        m.cbSize = size_of::<MONITORINFO>() as _;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut m) != 0 {
            info.ptMaxPosition = POINT {
                x: m.rcWork.left - m.rcMonitor.left,
                y: m.rcWork.top - m.rcMonitor.top,
            };
            info.ptMaxSize = POINT {
                x: m.rcWork.right - m.rcWork.left,
                y: m.rcWork.bottom - m.rcWork.top,
            };
        }
        return 0;
    }
    APP.with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else {
            return DefWindowProcW(hwnd, msg, wp, lp);
        };
        let Some(a) = slot.as_mut() else {
            if FAILED.with(|v| v.get()) {
                return failure(hwnd, msg, wp, lp);
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        };
        if a.closing {
            if msg == WM_CLOSE {
                return 0;
            }
            if msg == WM_TIMER {
                a.poll_capture();
                a.editor.poll();
            }
            if msg == WM_TIMER
                && a.player.collect()
                && !a.capture.busy()
                && a.editor.worker.is_none()
            {
                DestroyWindow(hwnd);
            }
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        let x = lp as i16 as i32;
        let y = (lp >> 16) as i16 as i32;
        if matches!(
            msg,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL | WM_KEYDOWN
        ) {
            a.last_mouse = Instant::now();
            a.panel.pending = Option::None;
        }
        match msg {
            WM_SETCURSOR if a.idle_fullscreen() => {
                SetCursor(null_mut());
                return 1;
            }
            WM_CLOSE => {
                if a.addons.job.is_some() {
                    a.page(Page::Addons);
                    a.note("Please wait for the component operation to finish");
                    return 0;
                }
                if !a.updates.restarting {
                    a.checkpoint();
                }
                a.closing = true;
                ShowWindow(hwnd, SW_HIDE);
                a.retire();
                if a.player.collect() && !a.capture.busy() && a.editor.worker.is_none() {
                    DestroyWindow(hwnd);
                }
                return 0;
            }
            WM_PAINT => {
                paint(a);
                return 0;
            }
            WM_TIMER if wp == 2 => {
                let target = if a.capture.open { 30 } else { 0 };
                let d = target - a.capture.height;
                a.capture.height += d.signum() * ((d.abs() + 2) / 3);
                if a.capture.height == target {
                    KillTimer(hwnd, 2);
                }
            }
            WM_TIMER => {
                a.expand_pending();
                a.player.collect();
                a.update();
                if a.view.mini && !a.active {
                    a.mini()
                }
                if a.full {
                    let mut p = zeroed();
                    GetCursorPos(&mut p);
                    if (p.x, p.y) != a.cursor {
                        a.cursor = (p.x, p.y);
                        a.last_mouse = Instant::now()
                    }
                    if GetForegroundWindow() == hwnd
                        && GetAncestor(WindowFromPoint(p), GA_ROOT) == hwnd
                    {
                        SetCursor(if a.idle_fullscreen() {
                            null_mut()
                        } else {
                            LoadCursorW(null_mut(), IDC_ARROW)
                        });
                    }
                }
                if a.smoke {
                    if a.queue.is_empty() {
                        match a.tick {
                            15 => {
                                a.panel.dismiss();
                                a.capture.open = true;
                                a.capture.height = 30;
                                a.editor.open = true;
                                for (name, end) in [
                                    ("Sunrise.mkv", 8000),
                                    ("City lights.mp4", 4500),
                                    ("Night train.mov", 5500),
                                ] {
                                    a.editor.seq.clips.push(edit::Clip {
                                        path: name.into(),
                                        start: 0,
                                        end,
                                    })
                                }
                                a.editor.seq.at = 3200;
                                a.editor.seq.cues.push(edit::Cue {
                                    text: "First light".into(),
                                    start: 3000,
                                    end: 6500,
                                    pixel: true,
                                });
                                a.editor.seq.cue = Some(0);
                            }
                            16 => {
                                SetWindowPos(
                                    hwnd,
                                    null_mut(),
                                    0,
                                    0,
                                    960,
                                    620,
                                    SWP_NOMOVE | SWP_NOZORDER,
                                );
                            }
                            17 => {
                                a.editor = Default::default();
                                a.capture.open = false;
                                a.capture.height = 0;
                            }
                            18 => a.page(Page::Welcome(false)),
                            19 => a.page(Page::Welcome(true)),
                            20 => a.act(Themes),
                            21..=27 => {
                                a.panel.dismiss();
                                a.settings.library.theme = (a.tick - 17) as usize;
                            }
                            28 => a.settings.library.theme = 0,
                            31 => a.page(Page::News),
                            32 => a.page(Page::Updates),
                            33 => a.page(Page::Addons),
                            29 => {
                                a.settings.library.archive.added =
                                    vec!["../qa/study-test.mkv".into(), "../qa/sample.mp4".into()];
                                a.feature(Feature::Show(Tab::Collection))
                            }
                            47 => a.feature(Feature::Show(Tab::Collection)),
                            49 => a.page(Page::Plus(Tab::Clips)),
                            50 => a.page(Page::Plus(Tab::Extras)),
                            6 => a.act(More),
                            7 => a.act(Prefs),
                            8 => a.act(Open),

                            9 => {
                                a.settings.library.recent = vec![
                                    PathBuf::from("../qa/chapters.mkv"),
                                    PathBuf::from("../qa/episode2.mp4"),
                                    PathBuf::from("../qa/screening.mp4"),
                                ];
                                let file = a.settings.library.recent[0].clone();
                                a.settings.library.pin(&file);
                                a.settings.record(&file, 2540000, 3750000);
                                a.act(Recent);
                            }
                            10 => {
                                a.panel.dismiss();
                                a.settings.library.theme = 1;
                            }
                            11 => {
                                a.settings.library.theme = 2;
                                a.act(Help)
                            }
                            12 => {
                                a.panel.dismiss();
                                a.settings.library.theme = 3;
                            }
                            13 => {
                                a.settings.library.theme = 0;
                                a.act(Tools)
                            }
                            _ => {}
                        }
                    } else {
                        match a.tick {
                            12 => a.act(Sub),
                            13 => a.act(Audio),
                            14 => a.act(List),
                            15 => a.panel.dismiss(),
                            26 => a.act(Sub),
                            27 => {
                                a.adjust_delay(100);
                                a.panel.dismiss()
                            }
                            28 => a.adjust_delay(0),
                            31 => a.act(Speed),
                            33 => a.panel.dismiss(),
                            _ => {}
                        }
                    }
                }
                if a.smoke && a.queue.is_empty() && a.tick == 10 {
                    SetWindowPos(hwnd, null_mut(), 0, 0, 492, 300, SWP_NOMOVE | SWP_NOZORDER);
                }
                if a.smoke && a.queue.is_empty() && a.tick == 12 {
                    a.hover = Open;
                }
                if a.smoke && matches!(a.tick, 5..=16 | 18..=28 | 31..=33 | 47..=50) {
                    paint(a)
                }
                if !a.smoke && IsIconic(hwnd) != 0 {
                    return 0;
                }
                if a.full
                    && a.hits.is_empty()
                    && a.plus.dialogue.native.is_none()
                    && a.plus.dialogue.replay.is_none()
                    && a.last_mouse.elapsed().as_secs() >= 3
                    && a.active
                    && a.player.video()
                {
                    return 0;
                }
            }
            WM_KILLFOCUS => {
                a.release_space();
                a.editor.drag = Option::None;
                a.gesture = Option::None;
                // The user may be choosing file types in Windows Settings.
                if a.panel.page != Page::Welcome(false) {
                    a.panel.dismiss();
                }
                a.panel.pending = Option::None;
                a.hover = None;
                a.pressed = None;
                a.preview = -1;
            }
            WM_DROPFILES => {
                let h = wp as HDROP;
                let mut paths = vec![];
                for i in 0..DragQueryFileW(h, u32::MAX, null_mut(), 0) {
                    let mut buf = vec![0u16; 32768];
                    let n = DragQueryFileW(h, i, buf.as_mut_ptr(), buf.len() as _) as usize;
                    paths.push(String::from_utf16_lossy(&buf[..n]).into())
                }
                DragFinish(h);
                if a.editor.open && !a.view.mini {
                    a.editor.import(paths)
                } else {
                    a.load(paths)
                }
            }
            0x02a3 => {
                a.hover = None;
                a.panel.pending = Option::None;
                a.panel.switched = false;
            }
            WM_MOUSEMOVE => {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tracking);
                if !a.full || (x, y) != a.cursor_client() {
                    a.last_mouse = Instant::now();
                }
                a.pointer_x = x;
                let target = a.hit(x, y);
                if a.hover != target {
                    a.hover = target;
                    a.menu_motion(target);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
                a.editor.motion(x);
                a.drag(x)
            }
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                a.pressed = a.hit(x, y);
                if a.panel.open()
                    && !(matches!(
                        a.pressed,
                        Classic(_) | BarMenu | Row(_) | Inside | Find | Dismiss | Close | Min | Max
                    ) || (a.panel.page == Page::Plus(Tab::Collection)
                        && matches!(a.pressed, Plus(_))))
                {
                    a.panel.dismiss();
                    a.pressed = None;
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                }
                if let Edit(op @ (Op::Track(_) | Op::Ruler | Op::Cue(..))) = a.pressed {
                    a.editor.begin(op, x)
                }
                a.drag(x)
            }
            WM_LBUTTONUP => {
                ReleaseCapture();
                let b = a.pressed;
                a.drag(x);
                a.pressed = None;
                if a.editor.drag.is_some() {
                    a.editor.release(x);
                    a.show_source();
                } else if b == Seek {
                    a.seek_source(a.preview);
                    a.preview = -1
                } else if b == a.hit(x, y) {
                    if a.panel.switched && matches!(b, Classic(_)) {
                        a.panel.switched = false;
                    } else {
                        a.act(b);
                    }
                    if a.settings.library.sfx && !a.smoke && !matches!(b, None | Inside | Vol) {
                        welcome::click()
                    }
                }
            }
            WM_LBUTTONDBLCLK
                if y < client_height(hwnd) - BAR
                    && a.hit(x, y) == None
                    && (!a.editor.open
                        || y < client_height(hwnd)
                            - editor_height(
                                client_height(hwnd) - if a.full { 0 } else { HEAD + MENU_H },
                            )) =>
            {
                a.act(Full)
            }
            WM_APPCOMMAND => {
                if a.media_key(((lp >> 16) & 0xfff) as u32) {
                    return 1;
                } else {
                    return DefWindowProcW(hwnd, msg, wp, lp);
                }
            }
            WM_RBUTTONDOWN if !a.settings.library.no_gestures && a.active && !a.panel.open() => {
                a.gesture = Some((x, y));
                SetCapture(hwnd);
            }
            WM_RBUTTONUP => {
                if let Some((sx, sy)) = a.gesture.take() {
                    ReleaseCapture();
                    let (dx, dy) = (x - sx, y - sy);
                    if dx.abs().max(dy.abs()) >= 30 {
                        if dx.abs() >= dy.abs() {
                            a.seek_source(a.player.time() + i64::from(dx) * 100)
                        } else {
                            a.volume(a.volume - dy / 3)
                        }
                        return 0;
                    }
                }
                a.act(More);
                a.panel.anchor = Some((x, y));
            }
            m if m == WM_APP + 1 => a.act(BarMenu),
            WM_MOUSEWHEEL => {
                let d = ((wp >> 16) as i16).signum() as i32;
                if a.panel.open() {
                    a.panel.focus((a.panel.pos as i32 - 3 * d).max(0) as usize)
                } else {
                    a.volume(a.volume + d * 5)
                }
            }
            WM_KEYUP if wp == 32 => {
                if a.release_space() {
                    a.act(Play)
                }
            }
            WM_CHAR
                if matches!(
                    a.panel.page,
                    Page::Plus(Tab::Input | Tab::Limit | Tab::Search)
                ) =>
            {
                a.plus_char(wp as u32)
            }
            WM_CHAR if !a.panel.open() && a.editor.draft.is_some() => {
                if let Some(c) = char::from_u32(wp as u32).filter(|c| !c.is_control()) {
                    let s = a.editor.draft.as_mut().unwrap();
                    if s.chars().count() < 60 {
                        s.push(c)
                    }
                }
            }
            WM_CHAR if a.panel.search.is_some() => {
                a.panel.find_char(wp as u32);
                a.hover = None;
            }
            WM_SYSKEYDOWN if (37..=40).contains(&wp) && !a.panel.open() => {
                a.feature(Feature::Line(match wp {
                    37 => -1,
                    39 => 1,
                    _ => 0,
                }))
            }
            WM_SYSKEYDOWN
                if !a.view.mini
                    && !a.editor.open
                    && lp & (1 << 29) != 0
                    && b"MPAVTWH".contains(&(wp as u8)) =>
            {
                if lp & (1 << 30) == 0 {
                    let id = b"MPAVTWH"
                        .iter()
                        .position(|&v| v as usize == wp)
                        .unwrap_or_default();
                    a.act(Classic(id));
                    if a.panel.anchor.is_none() {
                        a.panel.anchor = Some((4, MENU_H));
                    }
                }
            }
            WM_SYSKEYDOWN if wp == 121 => a.feature(Feature::Show(Tab::Extras)),
            WM_KEYDOWN if a.editor.drag.is_some() => return 0,
            WM_KEYDOWN => {
                let k = wp as u32;
                let ctrl = GetKeyState(17) < 0;
                if a.view.mini && matches!(k, 76 | 86 | 65 | 188 | 112 | 67 | 84 | 79) {
                    a.mini()
                }
                if a.panel.open() {
                    a.hover = None;
                    a.panel_key(k, ctrl);
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                }
                if let Some(s) = &mut a.editor.draft {
                    match k {
                        8 => {
                            s.pop();
                        }
                        13 => a.editor.action(Op::Done, a.smoke),
                        27 => a.editor.draft = Option::None,
                        _ => {}
                    }
                    InvalidateRect(hwnd, null_mut(), 0);
                    return 0;
                }
                if k == 32 && a.active && a.player.state() == 3 && !a.editor.open {
                    if lp & (1 << 30) == 0 {
                        a.plus.space = Some(Instant::now())
                    }
                    return 0;
                }
                if k == 32 && lp & (1 << 30) != 0 {
                    return 0;
                }
                let k = if ctrl || a.smoke {
                    k
                } else {
                    a.settings.library.translate(k)
                };
                let action = match k {
                    119 => Plus(Feature::Show(Tab::Collection)),
                    120 => Plus(Feature::Show(Tab::Study)),
                    121 => Plus(Feature::Show(Tab::Extras)),
                    70 if ctrl => Plus(Feature::Show(Tab::Search)),
                    69 if ctrl => Plus(Feature::Show(Tab::Clips)),
                    66 if ctrl => Plus(Feature::Mark),
                    77 if ctrl => Plus(Feature::Show(Tab::Marks)),
                    68 if ctrl => Plus(Feature::Replay),
                    67 if ctrl => Plus(Feature::CopyLine),
                    71 if ctrl => Plus(Feature::SaveLine),
                    90 if ctrl && !a.editor.open => Plus(Feature::UndoSeek),
                    83 if ctrl && GetKeyState(16) < 0 => {
                        Plus(Feature::Instant(extras::SPANS[a.plus.span] as u32))
                    }
                    82 if !ctrl => Recent,
                    176 => Next,
                    177 => Prev,
                    178 => Stop,
                    179 => Play,
                    37 | 39 if a.editor.open && !a.editor.seq.clips.is_empty() => {
                        let s = &mut a.editor.seq;
                        let step = if GetKeyState(16) < 0 { 1000 } else { 100 };
                        s.at = (s.at + if k == 37 { -step } else { step }).clamp(0, s.total());
                        s.selected = s.locate(s.at);
                        a.show_source();
                        None
                    }
                    37 | 39 if GetKeyState(16) < 0 => {
                        a.seek_source(a.player.time() + if k == 37 { -30000 } else { 30000 });
                        None
                    }
                    74 => UseTool(Tool::Earlier),
                    75 if !ctrl => UseTool(Tool::Later),
                    73 => UseTool(Tool::Mini),
                    27 if a.view.mini => UseTool(Tool::Mini),
                    88 => UseTool(Tool::Shot),
                    89 => UseTool(Tool::Pin),
                    66 => LoopPoint,
                    117 => Advanced,
                    118 => Quick,
                    27 if a.editor.open => Quick,
                    46 if a.editor.open => Edit(Op::Delete),
                    90 if ctrl && a.editor.open => Edit(Op::Undo),
                    75 if ctrl && a.editor.open => Edit(Op::Split),
                    82 if ctrl => Record,
                    188 if GetKeyState(16) < 0 => Reverse,
                    190 => Step,
                    84 => Tools,
                    67 => Chapters,
                    33 | 34 => {
                        let t = a.player.time();
                        let idx = a.chapters.partition_point(|c| c.0 <= t);
                        let n = if k == 33 { idx.saturating_sub(2) } else { idx };
                        if let Some((time, name)) = a.chapters.get(n).cloned() {
                            a.seek_source(time);
                            a.note(&name)
                        } else {
                            a.note("No further chapters")
                        }
                        None
                    }
                    76 if ctrl => Add,
                    112 => Help,
                    188 => Prefs,
                    71 | 72 => {
                        a.adjust_delay(if k == 71 { -100 } else { 100 });
                        None
                    }
                    219 | 221 | 8 => {
                        let order = [4, 5, 0, 1, 2, 3];
                        let i = order.iter().position(|v| *v == a.rate).unwrap_or(2);
                        a.set_rate(if k == 8 {
                            0
                        } else if k == 219 {
                            order[i.saturating_sub(1)]
                        } else {
                            order[(i + 1).min(5)]
                        });
                        None
                    }
                    36 => {
                        a.seek_source(0);
                        None
                    }
                    32 => Play,
                    37 => Back,
                    39 => Forward,
                    38 => {
                        a.volume(a.volume + 5);
                        None
                    }
                    40 => {
                        a.volume(a.volume - 5);
                        None
                    }
                    70 | 122 => Full,
                    27 if a.full => Full,
                    77 => Mute,
                    78 => Next,
                    80 => Prev,
                    86 => Sub,
                    65 => Audio,
                    76 => List,
                    79 if ctrl && GetKeyState(16) < 0 => Folder,
                    79 if ctrl => Open,
                    83 => Stop,
                    _ => None,
                };
                a.act(action)
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        InvalidateRect(hwnd, null_mut(), 0);
        0
    })
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const u32, size: u32) -> i32;
}
// Windows 11 applies these colors to the native resize border and caption.
// Older versions ignore the unsupported attributes.
unsafe fn frame(win: HWND) {
    for (attr, color) in [(20, 1), (34, 0x725751), (35, 0x392825), (36, 0xeae4e1)] {
        DwmSetWindowAttribute(win, attr, &color, 4);
    }
}
unsafe fn video_surface(win: HWND) -> HWND {
    CreateWindowExW(
        0,
        w!("KittixVideo"),
        null_mut(),
        WS_CHILD | WS_DISABLED | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
        0,
        0,
        640,
        360,
        win,
        null_mut(),
        GetModuleHandleW(null_mut()),
        null_mut(),
    )
}
fn main() {
    if !cfg!(test)
        && std::env::args_os()
            .nth(1)
            .is_some_and(|s| s == "--choose-defaults")
    {
        defaults::run();
        return;
    }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null_mut());
        let mut wc: WNDCLASSW = zeroed();
        wc.hInstance = instance;
        wc.lpszClassName = w!("KittixVideo");
        wc.hbrBackground = GetStockObject(BLACK_BRUSH);
        wc.lpfnWndProc = Some(DefWindowProcW);
        RegisterClassW(&wc);
        wc.lpszClassName = w!("KittixWindow");
        wc.lpfnWndProc = Some(window);
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        let resource_id = 1usize;
        wc.hIcon = LoadIconW(instance, std::ptr::without_provenance(resource_id));
        wc.style = CS_DBLCLKS;
        RegisterClassW(&wc);
        let win = CreateWindowExW(
            0,
            wc.lpszClassName,
            w!("Kittix"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            960,
            620,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if win.is_null() {
            return;
        }
        frame(win);
        SetWindowPos(
            win,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
        let screen = video_surface(win);
        let player = match Player::new(screen) {
            Ok(p) => p,
            Err(_) => {
                if cfg!(test) {
                    panic!("Window test needs the VLC runtime")
                }
                FAILED.with(|v| v.set(true));
                SetWindowPos(win, null_mut(), 0, 0, 512, 180, SWP_NOMOVE | SWP_NOZORDER);
                ShowWindow(win, SW_SHOW);
                let mut msg = zeroed();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                return;
            }
        };
        let smoke = cfg!(test) || std::env::args_os().any(|s| s == "--smoke");
        let settings = if smoke {
            settings::Settings::default()
        } else {
            settings::Settings::load()
        };
        let mut a = App {
            addons: Default::default(),
            updates: Default::default(),
            plus: Default::default(),
            capture: Default::default(),
            editor: Default::default(),
            view: Default::default(),
            panel: Panel::default(),
            clip: Option::None,
            was_max: false,
            win,
            screen,
            player,
            queue: vec![],
            index: 0,
            active: false,
            volume: settings.volume.clamp(0, 100),
            settings,
            cursor: (0, 0),
            muted: false,
            loop_a: Option::None,
            loop_b: Option::None,
            chapters: vec![],
            rate: 0,
            full: false,
            old: zeroed(),
            hits: vec![],
            hover: None,
            pressed: None,
            preview: -1,
            thumbs: Default::default(),
            intermission: Option::None,
            sleep: Option::None,
            sleep_at_end: false,
            gesture: Option::None,
            pointer_x: 0,
            tick: 0,
            message: String::new(),
            shown: Instant::now(),
            last_mouse: Instant::now(),
            loaded: false,
            smoke,
            closing: false,
            switched: Instant::now(),
            used: false,
        };
        let paths = std::env::args_os()
            .skip(1)
            .filter(|s| s != "--smoke")
            .filter_map(|s| std::path::absolute(s).ok())
            .collect::<Vec<_>>();
        if !cfg!(test) && !paths.is_empty() {
            a.load(paths)
        } else if !smoke && !a.settings.library.welcomed {
            a.page(Page::Welcome(false))
        }
        a.startup_updates();
        APP.with(|c| *c.borrow_mut() = Some(a));
        #[cfg(test)]
        {
            if cfg!(test) {
                window_tests::exercise(win);
                APP.with(|c| c.borrow_mut().take());
                return;
            }
        }
        DragAcceptFiles(win, 1);
        ShowWindow(win, SW_SHOW);
        SetTimer(win, 1, 100, Option::None);
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|c| c.borrow_mut().take());
    }
}
