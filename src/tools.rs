use super::*;
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub night: bool,
    pub font: usize,
    pub size: usize,
    pub ink: usize,
    pub lift: usize,
}
const FONTS: [&str; 4] = ["Arial", "Consolas", "Verdana", "Georgia"];
const SIZES: [(&str, i32); 4] = [("Normal", 16), ("Large", 12), ("Larger", 9), ("Small", 20)];
const COLORS: [(&str, i32); 4] = [
    ("White", 0xffffff),
    ("Amber", 0xffd483),
    ("Mint", 0xaaffdf),
    ("Yellow", 0xffff00),
];
const LIFT: [i32; 4] = [0, 24, 48, 80];
const RATIOS: [&str; 5] = ["Auto", "16:9", "4:3", "1:1", "21:9"];
const ZOOM: [f32; 5] = [0., 0.5, 1., 1.5, 2.];
impl Preferences {
    pub fn options(&self) -> [String; 4] {
        [
            format!(":freetype-font={}", FONTS[self.font % 4]),
            format!(":freetype-rel-fontsize={}", SIZES[self.size % 4].1),
            format!(":freetype-color={}", COLORS[self.ink % 4].1),
            format!(":sub-margin={}", LIFT[self.lift % 4]),
        ]
    }
}
#[derive(Default)]
pub struct View {
    pub aspect: usize,
    pub crop: usize,
    pub rotation: usize,
    pub zoom: usize,
    pub pin: bool,
    pub mini: bool,
    pub restore: RECT,
    pub restore_max: bool,
    pub reload: Option<(i64, bool)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Aspect,
    Crop,
    Rotate,
    Zoom,
    Reset,
    Earlier,
    Later,
    Sync,
    Font,
    Size,
    Ink,
    Lift,
    Apply,
    Shot,
    Pin,
    Mini,
}
use Tool::*;
impl App {
    pub fn reopen(&mut self) {
        if !self.active {
            return;
        }
        let restore = (self.player.time(), self.player.state() == 4);
        let angle = self.view.rotation;
        self.play_rotated(self.index, angle);
        self.view.reload = Some(restore)
    }
    pub fn update_view(&self) {
        self.player.view(
            RATIOS[self.view.aspect],
            RATIOS[self.view.crop],
            ZOOM[self.view.zoom],
        );
    }
    pub unsafe fn topmost(&self) {
        SetWindowPos(
            self.win,
            if self.view.pin || self.view.mini {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    pub unsafe fn mini(&mut self) {
        self.panel.dismiss();
        if self.full {
            self.toggle()
        }
        if !self.view.mini {
            if !self.active {
                self.note("Open a video first");
                return;
            }
            self.view.restore_max = IsZoomed(self.win) != 0;
            if self.view.restore_max {
                ShowWindow(self.win, SW_RESTORE);
            }
            GetWindowRect(self.win, &mut self.view.restore);
            let mut m: MONITORINFO = zeroed();
            m.cbSize = size_of::<MONITORINFO>() as _;
            GetMonitorInfoW(
                MonitorFromWindow(self.win, MONITOR_DEFAULTTONEAREST),
                &mut m,
            );
            let audio = !self.player.video();
            self.view.mini = true;
            MINI.with(|m| m.set(true));
            SetWindowPos(
                self.win,
                HWND_TOPMOST,
                m.rcWork.right - if audio { 512 } else { 404 },
                m.rcWork.bottom - if audio { 222 } else { 236 },
                if audio { 492 } else { 384 },
                if audio { 202 } else { 216 },
                SWP_NOACTIVATE,
            );
        } else {
            self.view.mini = false;
            MINI.with(|m| m.set(false));
            let r = self.view.restore;
            SetWindowPos(
                self.win,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER,
            );
            self.topmost();
            if self.view.restore_max {
                ShowWindow(self.win, SW_MAXIMIZE);
            }
        }
        InvalidateRect(self.win, null_mut(), 0);
    }
    pub unsafe fn tool(&mut self, t: Tool) {
        match t {
            Aspect => self.view.aspect = (self.view.aspect + 1) % RATIOS.len(),
            Crop => self.view.crop = (self.view.crop + 1) % RATIOS.len(),
            Zoom => self.view.zoom = (self.view.zoom + 1) % ZOOM.len(),
            Rotate => {
                self.view.rotation = (self.view.rotation + 1) % 4;
                self.reopen();
                return;
            }
            Reset => {
                self.view.aspect = 0;
                self.view.crop = 0;
                self.view.zoom = 0;
                if self.view.rotation != 0 {
                    self.view.rotation = 0;
                    self.reopen();
                    return;
                }
            }
            Earlier | Later | Sync => {
                let ms = if t == Sync {
                    0
                } else {
                    self.player.audio_delay() + if t == Earlier { -50 } else { 50 }
                };
                if self.player.sync(ms) {
                    self.note(&format!("Audio {ms:+} ms"))
                } else {
                    self.note("Sync unavailable")
                }
                return;
            }
            Font | Size | Ink | Lift => {
                let prefs = &mut self.settings.prefs;
                let n = match t {
                    Font => &mut prefs.font,
                    Size => &mut prefs.size,
                    Ink => &mut prefs.ink,
                    _ => &mut prefs.lift,
                };
                *n = (*n % 4 + 1) % 4;
                if !self.smoke {
                    self.settings.save()
                }
                return;
            }
            Apply => {
                self.panel.dismiss();
                self.reopen();
                return;
            }
            Shot => {
                self.panel.dismiss();
                self.capture_action(UseTool(Shot));
                return;
            }
            Pin => {
                self.view.pin = !self.view.pin;
                self.topmost();
                return;
            }
            Mini => {
                self.mini();
                return;
            }
        }
        self.update_view();
    }
}
impl Panel {
    pub fn video_tools(&mut self, v: &View, audio: i64) {
        use panel::Cmd::Tool as Pick;
        self.caption = "Video and sound".into();
        self.push("Aspect ratio", RATIOS[v.aspect], Pick(Aspect), false);
        self.push("Crop", RATIOS[v.crop], Pick(Crop), false);
        self.push(
            "Rotate clockwise",
            format!("{} deg", 90 * v.rotation),
            Pick(Rotate),
            false,
        );
        self.push(
            "Zoom",
            if v.zoom == 0 {
                "Fit".into()
            } else {
                format!("{}x", ZOOM[v.zoom])
            },
            Pick(Zoom),
            false,
        );
        self.push("Reset picture", "", Pick(Reset), false);
        self.push("Audio earlier", "J", Pick(Earlier), false);
        self.push("Audio later", "K", Pick(Later), false);
        self.push(
            "Reset audio sync",
            format!("{audio:+} ms"),
            Pick(Sync),
            false,
        );
    }
    pub fn subtitle_style(&mut self, p: &Preferences) {
        use panel::Cmd::Tool as Pick;
        self.caption = "Subtitle style".into();
        self.push("Typeface", FONTS[p.font % 4], Pick(Font), false);
        self.push("Size", SIZES[p.size % 4].0, Pick(Size), false);
        self.push("Color", COLORS[p.ink % 4].0, Pick(Ink), false);
        self.push(
            "Bottom margin",
            format!("{} px", LIFT[p.lift % 4]),
            Pick(Lift),
            false,
        );
        self.push("Apply and reload", "Enter", Pick(Apply), false);
        self.foot = "Text subtitles only. Styled tracks may override.".into();
    }
}
