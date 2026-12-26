use super::*;
use extras::{CAPS, SHAPES, SPANS};
use panel::Cmd::{Do, Empty};
use Feature::*;
impl App {
    pub fn plus_menu(&mut self, tab: Tab) {
        let now = self.dialogue_time();
        let p = &mut self.panel;
        let lib = &self.settings.library;
        let d = &self.plus.dialogue;
        let on = |v| if v { "ON" } else { "OFF" };
        let link = |t| Do(Show(t));
        match tab {
            Tab::Extras => {
                p.caption = "Quick tools".into();
                for (name, hint, cmd) in [
                    ("Kittix Search", "Ctrl+F", Show(Tab::Search)),
                    ("Kittix Clips", "Ctrl+E", Show(Tab::Clips)),
                    ("Tape Collection", "F8", Show(Tab::Collection)),
                    ("Study subtitles", "F9", Show(Tab::Study)),
                    ("Bookmark scene", "Ctrl+B", Mark),
                    ("Saved scenes and words", "Ctrl+M", Show(Tab::Marks)),
                    ("What did they say?", "Ctrl+D", Replay),
                    ("Copy subtitle", "Ctrl+C", CopyLine),
                    ("Undo seek", "Ctrl+Z", UndoSeek),
                    ("Night audio", on(self.settings.prefs.night), Night),
                    ("Resume 5 seconds earlier", on(!lib.exact_resume), Smart),
                    ("Show finish time", on(self.plus.finish), Finish),
                ] {
                    p.push(name, hint, Do(cmd), hint == "ON")
                }
                p.foot = "Hold Space for 2x playback".into()
            }
            Tab::Search => {
                p.caption = format!("Kittix Search   {}_", d.query);
                p.foot = "Type to filter   Enter: jump   Ctrl+E: clip   Ctrl+C: copy".into();
                let query = d.query.to_lowercase();

                for (i, line) in d.lines().iter().enumerate() {
                    if line.lower.contains(&query) {
                        let playing = line.start <= now && line.end > now;
                        if playing {
                            p.pos = p.rows.len()
                        }
                        p.push(&line.text, clock(line.start), Do(Jump(i)), playing);
                    }
                }
                if p.rows.is_empty() {
                    p.push(
                        if d.job.is_some() {
                            "Reading subtitles..."
                        } else if d.tracks.is_empty() {
                            "No text subtitles. Load an SRT from CC."
                        } else {
                            "No matches"
                        },
                        "",
                        Empty,
                        false,
                    )
                }
            }
            Tab::Study => {
                p.caption = "Study subtitles".into();
                if d.tracks.is_empty() {
                    p.push(
                        if d.job.is_some() {
                            "Reading subtitles..."
                        } else {
                            "No text tracks. Load a subtitle file."
                        },
                        "",
                        panel::Cmd::Go(External),
                        false,
                    );
                    return;
                }
                p.push(
                    "Study overlay",
                    on(d.native.is_some()),
                    Do(Study),
                    d.native.is_some(),
                );
                for (j, idx) in [Some(d.primary), d.secondary].iter().enumerate() {
                    let name = if j == 0 { "Primary" } else { "Secondary" };
                    p.push(
                        format!(
                            "{}   {}",
                            name,
                            idx.and_then(|i| d.tracks.get(i)).map_or("Off", |t| &t.name)
                        ),
                        ">",
                        link(Tab::Sources(j == 1)),
                        false,
                    )
                }
                p.push("Pause after each line", on(d.auto), Do(Auto), d.auto);
                for (label, hint, cmd) in [
                    ("Previous line", "Alt+Left", Line(-1)),
                    ("Repeat line", "Alt+Down", Line(0)),
                    ("Next line", "Alt+Right", Line(1)),
                    ("Save line and vocabulary", "Ctrl+G", SaveLine),
                    ("Saved scenes and words", "Ctrl+M", Show(Tab::Marks)),
                    ("Search primary track", "Ctrl+F", Show(Tab::Search)),
                ] {
                    p.push(label, hint, Do(cmd), false)
                }
                for j in 0..2 {
                    let name = if j == 0 { "Primary" } else { "Secondary" };
                    let r = &lib.reading;
                    for (n, (key, v)) in [
                        (
                            "position",
                            ["Default", "Top", "Middle", "Bottom"][r.position[j] % 4],
                        ),
                        (
                            "color",
                            ["Default", "White", "Gold", "Mint"][r.color[j] % 4],
                        ),
                        ("size", ["Normal", "Large", "Small"][r.size[j] % 3]),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        p.push(format!("{name} {key}"), v, Do(Style(j * 3 + n)), false)
                    }
                }
                p.foot = "Esc to watch   F9 to change tracks".into()
            }
            Tab::Sources(second) => {
                p.caption = if second {
                    "Secondary subtitles"
                } else {
                    "Primary subtitles"
                }
                .into();
                if second {
                    p.push(
                        "Off",
                        "",
                        Do(Choose(true, usize::MAX)),
                        d.secondary.is_none(),
                    )
                }
                for (i, t) in d.tracks.iter().enumerate() {
                    p.push(
                        &t.name,
                        format!("{} lines", t.lines.len()),
                        Do(Choose(second, i)),
                        if second {
                            d.secondary == Some(i)
                        } else {
                            d.primary == i
                        },
                    )
                }
            }
            Tab::Clips => {
                p.caption = "Kittix Clips".into();
                p.push(
                    "Edit last segment",
                    format!("{}s", SPANS[self.plus.span]),
                    Do(EditLast),
                    false,
                );
                p.push(
                    "Replay length",
                    format!("{}s", SPANS[self.plus.span]),
                    Do(Range),
                    false,
                );
                for m in [10, 30, 60] {
                    p.push(
                        format!("Save last {m} seconds"),
                        "MP4",
                        Do(Instant(m)),
                        false,
                    )
                }
                let o = &self.editor.output;
                p.push("Center crop", SHAPES[o.shape], Do(Shape), false);
                p.push(
                    "MP4 size limit",
                    if o.custom > 0 {
                        format!("{} MB", o.custom)
                    } else if o.cap == 0 {
                        "Off".into()
                    } else {
                        format!("{} MB", CAPS[o.cap])
                    },
                    Do(Size),
                    false,
                );
                p.push("Custom size in MB", "Enter", Do(CustomSize), false);
                p.push(
                    "Include dialogue in new clips",
                    on(self.plus.captions),
                    Do(Captions),
                    self.plus.captions,
                );
                p.push(
                    "Pixel frame",
                    on(o.frame.is_some()),
                    Do(Frame),
                    o.frame.is_some(),
                );
                if !self.editor.seq.clips.is_empty() {
                    if !self.editor.open {
                        p.push("Open timeline", "F7", panel::Cmd::Go(Quick), false);
                    }
                    p.push("Export timeline as WebP", "", Do(Webp), false)
                }
                if self.editor.result.is_some() && self.editor.worker.is_none() {
                    p.push("Copy exported file", "", Do(CopyFile), false);
                    p.push("Watch export", "", Do(LastClip), false)
                }
                p.foot = if self.editor.worker.is_some() {
                    "Export running".into()
                } else {
                    "Ctrl+Shift+S saves the selected replay length".into()
                }
            }
            Tab::Marks => {
                p.caption = "Saved scenes and words".into();
                p.foot = "Enter: play   Del: remove".into();
                for (i, m) in lib.archive.marks.iter().enumerate() {
                    p.push(
                        format!("{}   {}", m.name, m.note),
                        clock(m.time),
                        Do(PlayMark(i)),
                        false,
                    )
                }
                if p.rows.is_empty() {
                    p.push("Save current scene", "Ctrl+B", Do(Mark), false)
                }
            }
            Tab::Input | Tab::Limit => {
                p.caption = if tab == Tab::Limit {
                    "Custom MP4 limit in MB"
                } else if matches!(self.plus.input, Some(Ok(_))) {
                    "Bookmark    Name | optional note"
                } else {
                    "Collection name"
                }
                .into();
                p.push(
                    format!("{}_", self.plus.paste),
                    "Enter",
                    Do(SaveInput),
                    true,
                );
                p.foot = "Type to edit   Enter to save   Esc to cancel".into()
            }
            _ => self.collection_menu(tab),
        }
    }
    pub unsafe fn plus_key(&mut self, k: u32, ctrl: bool) -> bool {
        let Page::Plus(tab) = self.panel.page else {
            return false;
        };
        let i = self.panel.pos;
        let item = self.panel.rows.get(i).map(|r| r.cmd.clone());
        if k == 27 {
            if matches!(tab, Tab::Groups | Tab::Entry(_)) {
                self.page(Page::Plus(Tab::Collection));
                return true;
            }
            return false;
        }
        if tab == Tab::Clips && k == 118 {
            self.panel.dismiss();
            if !self.editor.open {
                self.act(Quick)
            }
            return true;
        }
        if tab == Tab::Study && ctrl && k == 70 {
            self.feature(Show(Tab::Search));
            return true;
        }
        if matches!(tab, Tab::Input | Tab::Limit) {
            match k {
                8 => {
                    self.plus.paste.pop();
                    self.page(Page::Plus(tab))
                }
                13 => self.feature(SaveInput),
                _ => {}
            }
            return true;
        }
        if tab == Tab::Search {
            if k == 8 {
                self.plus.dialogue.query.pop();
                self.page(Page::Plus(tab));
                return true;
            }
            if let Some(Do(Jump(n))) = item {
                if ctrl && k == 69 {
                    self.feature(ClipLine(n));
                    return true;
                }
                if ctrl && k == 67 {
                    let ok =
                        extras::clipboard(self.win, &self.plus.dialogue.lines()[n].text, false);
                    self.panel.foot = if ok {
                        "Copied"
                    } else {
                        "Clipboard unavailable"
                    }
                    .into();
                    return true;
                }
            }
            return !matches!(k, 13 | 38 | 40 | 33 | 34 | 36 | 35);
        }
        if tab == Tab::Collection {
            return self.collection_key(k);
        }
        if let Some(Do(PlayMark(n))) = item {
            if k == 46 {
                self.feature(DeleteMark(n));
                return true;
            }
        }
        false
    }
    pub unsafe fn plus_char(&mut self, code: u32) {
        let s = if self.panel.page == Page::Plus(Tab::Search) {
            &mut self.plus.dialogue.query
        } else {
            &mut self.plus.paste
        };
        if let Some(c) = char::from_u32(code).filter(|c| !c.is_control()) {
            if s.chars().count() < 200 {
                s.push(c);
                self.page(self.panel.page)
            }
        }
    }
}
