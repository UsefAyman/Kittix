use super::*;
use panel::Cmd::{Empty, Go, PageLink};
pub const LABELS: [&str; 7] = [
    "Media", "Playback", "Audio", "Video", "Tools", "View", "Help",
];
impl App {
    // Only explicit navigation rows may expand. Never execute a command
    // (including a download, file picker or playback action) on hover.
    fn expandable(&self, i: usize) -> bool {
        self.panel.binding.is_none()
            && self.panel.rows.get(i).is_some_and(|row| {
                row.hint.trim() == ">"
                    && matches!(
                        row.cmd,
                        Go(Speed | VideoOptions | SubStyle | Themes | Keys | Sleep)
                            | PageLink(
                                Page::Devices | Page::Info | Page::Welcome(_) | Page::Addons
                            )
                            | panel::Cmd::Do(Feature::Show(Tab::Sources(_)))
                    )
            })
    }

    pub unsafe fn menu_motion(&mut self, target: Act) {
        if self.pressed != None || !self.panel.open() {
            return;
        }
        self.panel.pending = Option::None;
        self.panel.switched = false;
        match target {
            Classic(id)
                if self.panel.menu_root.is_some() && self.panel.page != Page::Classic(id) =>
            {
                self.act(target);
                self.hover = target;
                self.panel.switched = true;
            }
            Row(i) if self.expandable(i) => self.panel.pending = Some((i, Instant::now())),
            _ => {}
        }
    }

    pub unsafe fn expand_pending(&mut self) {
        let Some((i, since)) = self.panel.pending else {
            return;
        };
        if since.elapsed().as_millis() < 300 {
            return;
        }
        self.panel.pending = Option::None;
        if self.hover == Row(i) && self.pressed == None && self.expandable(i) {
            let root = self.panel.menu_root;
            self.activate(i, false);
            self.panel.menu_root = root;
        }
    }

    pub fn classic(&mut self, id: usize) {
        let p = &mut self.panel;
        p.caption = LABELS[id].into();
        let show = |t| Plus(Feature::Show(t));
        let rows: &[(&str, &str, Act)] = match id {
            0 => &[
                ("Open file", "Ctrl+O", Open),
                ("Open folder", "Ctrl+Shift+O", Folder),
                ("Add to queue", "", Add),
                ("Recent files", "R", Recent),
                ("Tape Collection", "F8", show(Tab::Collection)),
                ("Quit", "Alt+F4", Close),
            ],
            1 => &[
                ("Play / Pause", "Space", Play),
                ("Stop", "", Stop),
                ("Previous", "", Prev),
                ("Next", "", Next),
                ("Speed", ">", Speed),
                ("Chapters", "C", Chapters),
                ("Previous frame", "", Reverse),
                ("Next frame", ".", Step),
                ("A-B loop", "B", LoopPoint),
                ("Record segment", "", Record),
                ("Sleep timer", "", Sleep),
            ],
            2 => &[
                ("Audio track", "A", Audio),
                ("Mute / Unmute", "", Mute),
                ("Audio sync", ">", VideoOptions),
                ("Night audio", "", Plus(Feature::Night)),
            ],
            3 => &[
                ("Subtitle track", "V", Sub),
                ("Load subtitles", "", External),
                ("Subtitle style", ">", SubStyle),
                ("Aspect ratio / Crop / Zoom", ">", VideoOptions),
                ("Snapshot", "X", UseTool(Tool::Shot)),
                ("Study subtitles", "F9", show(Tab::Study)),
            ],
            4 => &[
                ("Quick Edit", "F7", Quick),
                ("Kittix Search", "Ctrl+F", show(Tab::Search)),
                ("Kittix Clips", "Ctrl+E", show(Tab::Clips)),
                ("Quick tools", "F10", show(Tab::Extras)),
                ("Playback tools", "T", Tools),
                ("Preferences", ",", Prefs),
            ],
            5 => &[
                ("Fullscreen", "F", Full),
                ("Always on top", "Y", UseTool(Tool::Pin)),
                ("Mini player", "I", UseTool(Tool::Mini)),
                ("Advanced controls", "F6", Advanced),
                ("Queue", "L", List),
                ("Theme", ">", Themes),
            ],
            _ => &[("Shortcuts", "F1", Help), ("Customize keys", "", Keys)],
        };
        for &(name, hint, action) in rows {
            let marked = match action {
                Full => self.full,
                UseTool(Tool::Pin) => self.view.pin,
                Advanced => self.capture.open,
                Quick => self.editor.open,
                Plus(Feature::Night) => self.settings.prefs.night,
                _ => false,
            };
            let key = if hint.len() == 1 && hint.as_bytes()[0].is_ascii_uppercase() {
                self.settings.library.hint(hint.chars().next().unwrap())
            } else {
                hint.into()
            };
            p.push(name, key, Go(action), marked)
        }
        match id {
            2 => p.push("Audio device", ">", PageLink(Page::Devices), false),
            4 => p.push("Media information", ">", PageLink(Page::Info), false),
            6 => {
                p.push("Welcome", "", PageLink(Page::Welcome(false)), false);
                p.push("About Kittix", "", PageLink(Page::About), false);
                p.push(
                    if self.updates.available() {
                        "Update available"
                    } else {
                        "Check for updates"
                    },
                    "",
                    PageLink(Page::Updates),
                    self.updates.available(),
                );
                p.push("What's new", "", PageLink(Page::News), false);
            }
            _ => (),
        }
    }
    pub fn information(&mut self, page: Page) {
        let p = &mut self.panel;
        match page {
            Page::About => {
                p.caption = "About Kittix".into();
                p.push(
                    "Kittix for Windows",
                    env!("CARGO_PKG_VERSION"),
                    Empty,
                    false,
                );
                p.push("Local playback", "Rust + libVLC 3", Empty, false);
                p.push("Snapshots and Quick Edit", "FFmpeg", Empty, false);
                p.push("Keyboard shortcuts", "F1", Go(Help), false);
            }
            Page::Devices => {
                p.caption = "Audio device".into();
                let (active, devices) = self.player.devices();
                for (id, name) in devices {
                    p.push(name, "", panel::Cmd::Device(id.clone()), Some(id) == active)
                }
                if p.rows.is_empty() {
                    p.push(
                        "No devices reported by VLC. Start playback first.",
                        "",
                        Empty,
                        false,
                    )
                }
            }
            _ => {
                p.caption = "Media information".into();
                if let Some(file) = self.queue.get(self.index).filter(|_| self.active) {
                    p.push(title(file), ext(file).to_uppercase(), Empty, true);
                    p.push("Duration", clock(self.player.length()), Empty, false);
                    if let Ok(m) = file.metadata() {
                        p.push(
                            "File size",
                            format!("{:.2} MiB", m.len() as f64 / 1048576.),
                            Empty,
                            false,
                        )
                    }
                    if let Some((w, h)) = self.player.dimensions() {
                        p.push("Video", format!("{w} x {h}"), Empty, false)
                    }
                    for sub in [false, true] {
                        let (active, tracks) = self.player.tracks(sub);
                        for (id, name) in tracks.into_iter().filter(|(id, _)| *id >= 0) {
                            p.push(
                                name,
                                if sub { "Subtitles" } else { "Audio" },
                                Empty,
                                id == active,
                            )
                        }
                    }
                } else {
                    p.push(
                        "Open a video or audio file to see its details.",
                        "",
                        Go(Open),
                        false,
                    )
                }
            }
        }
    }
}
