use super::*;
use extras::SPANS;
use Feature::*;
#[derive(Default, Clone, Copy)]
pub struct Output {
    pub cap: usize,
    pub custom: u32,
    pub shape: usize,
    pub frame: Option<(u32, u32)>,
}
impl App {
    pub unsafe fn open_excerpt(&mut self, start: i64, end: i64, instant: bool) {
        if !self.active || !self.player.video() {
            self.note("Open a video first");
            return;
        }
        let end = end.min(self.player.length());
        let start = start.max(0);
        if end - start < 100 {
            self.note("Play a little longer");
            return;
        }
        let mut seq = edit::Sequence::default();
        seq.clips.push(edit::Clip {
            path: self.queue[self.index].clone(),
            start,
            end,
        });
        if self.plus.captions {
            self.scan_dialogue();
            if self.plus.dialogue.job.is_some() {
                self.panel.foot = "Indexing subtitles. Try again shortly.".into();
                self.note("Reading subtitles. Try again");
                return;
            }
            let delay = self.player.delay();
            for line in self.plus.dialogue.lines() {
                let left = (line.start + delay).max(start);
                let right = (line.end + delay).min(end);
                if right > left {
                    seq.cues.push(edit::Cue {
                        start: left - start,
                        end: right - start,
                        text: line.text.clone(),
                        pixel: false,
                    })
                }
            }
        }
        self.panel.dismiss();
        if instant {
            if self.editor.worker.is_some() {
                self.note("Export in progress");
                return;
            }
            self.editor.send(seq, "mp4", self.smoke);
            self.note("Saving replay...")
        } else {
            let old = std::mem::replace(&mut self.editor.seq, seq);
            if !old.clips.is_empty() {
                self.editor.remember(old)
            }
            if !self.editor.open {
                self.act(Quick)
            }
            self.show_source();
            self.editor.status = "Trim or export this scene".into()
        }
    }
    pub unsafe fn clip_action(&mut self, f: Feature) {
        let pos = self.panel.pos;
        let output = &mut self.editor.output;
        match f {
            Instant(_) | EditLast => {
                let ms = if let Instant(n) = f {
                    i64::from(n) * 1000
                } else {
                    SPANS[self.plus.span] * 1000
                };
                let t = self.player.time();
                self.open_excerpt(t - ms, t, f != EditLast);
                return;
            }
            Range => self.plus.span = (self.plus.span + 1) % 3,
            Shape => output.shape = (output.shape + 1) % 4,
            Size => {
                output.custom = 0;
                output.cap = (output.cap + 1) % extras::CAPS.len();
            }
            CustomSize => {
                self.plus.paste.clear();
                self.page(Page::Plus(Tab::Limit));
                return;
            }
            Frame => {
                output.frame = if output.frame.is_some() {
                    Option::None
                } else {
                    Some(ui::frame_colors(self.settings.library.theme))
                }
            }
            Captions => {
                self.plus.captions = !self.plus.captions;
                if self.plus.captions {
                    self.scan_dialogue()
                }
            }
            Webp => {
                self.panel.dismiss();
                self.editor
                    .send(self.editor.seq.clone(), "webp", self.smoke);
                return;
            }
            LastClip | CopyFile => {
                if let Some(p) = self.editor.result.clone().filter(|f| f.is_file()) {
                    self.panel.dismiss();
                    if f == CopyFile {
                        let ok = extras::clipboard(self.win, &p.to_string_lossy(), true);
                        self.note(if ok {
                            "File copied"
                        } else {
                            "Clipboard unavailable"
                        })
                    } else {
                        self.load(vec![p])
                    }
                }
                return;
            }
            _ => return,
        }
        self.page(Page::Plus(Tab::Clips));
        self.panel.focus(pos);
    }
}
impl edit::Editor {
    pub fn send(&mut self, seq: edit::Sequence, ext: &str, smoke: bool) {
        if self.worker.is_some() || seq.clips.is_empty() {
            return;
        }
        let Ok(path) = capture::destination(ext, smoke) else {
            self.status = "Output unavailable".into();
            return;
        };
        self.progress = Default::default();
        let progress = self.progress.clone();
        let options = self.output;
        self.result = Some(path.clone());
        self.worker = Some(std::thread::spawn(move || {
            render::export_with(seq, &path, &progress, options)
        }));
    }
}
