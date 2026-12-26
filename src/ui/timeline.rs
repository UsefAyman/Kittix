use super::*;
use crate::edit::Op;

pub(crate) fn editor_height(h: i32) -> i32 {
    (h * 39 / 100).clamp(149, 320)
}
fn stamp(t: i64) -> String {
    format!("{}.{:03}", clock(t), t % 1000)
}
impl Canvas {
    pub(super) unsafe fn workspace(&self, a: &mut App, w: i32, head: i32, y: i32, h: i32) {
        use Op::*;
        let tall = h - y >= 207;
        let wide = w >= 740;
        let busy = a.editor.worker.is_some();
        let draft = a.editor.draft.is_some();
        self.fill(0, head, w, 42, 0x191c2b);
        self.fill(0, head + 41, w, 1, EDGE);
        let back = if wide { 139 } else { 86 };
        self.deck_key(
            a,
            rect(10, head + 7, back, 28),
            Quick,
            if wide { "Back to player" } else { "Player" },
            &[8, 16, 32, 127, 32, 16, 8],
            MINT,
        );
        if wide {
            self.icon(
                back + 38,
                head + 20,
                &[1539, 2309, 1290, 756, 120, 756, 1290, 2309, 1539],
                GOLD,
            );
            self.label(
                rect(back + 54, head, 105, 42),
                "QUICK EDIT",
                14,
                TEXT,
                false,
            );
        }
        self.deck_key(
            a,
            rect(if wide { 325 } else { 104 }, head + 7, 98, 28),
            Plus(Feature::Show(Tab::Clips)),
            "Kittix Clips",
            &[],
            GOLD,
        );
        let add = if wide { 110 } else { 82 };
        self.deck_key(
            a,
            rect(w - add - 184, head + 7, add, 28),
            Import,
            if wide { "Add clips" } else { "Import" },
            &[8, 8, 8, 127, 8, 8, 8],
            MINT,
        );
        if busy {
            let n = a
                .editor
                .progress
                .load(std::sync::atomic::Ordering::Relaxed)
                .min(99);
            self.deck_key(
                a,
                rect(w - 170, head + 7, 158, 28),
                Edit(Cancel),
                &format!("Cancel export  {n}%"),
                &[],
                GOLD,
            )
        } else {
            self.deck_key(
                a,
                rect(w - 170, head + 7, 98, 28),
                Edit(MP4),
                "Save MP4",
                &[8, 8, 8, 42, 28, 8, 0, 127],
                GOLD,
            );
            self.deck_key(
                a,
                rect(w - 66, head + 7, 54, 28),
                Edit(Gif),
                "GIF",
                &[],
                GOLD,
            )
        }
        self.fill(0, y, w, h - y, PANEL);
        self.fill(0, y, w, 1, EDGE);
        let transport = if tall { 42 } else { 32 };
        let row = if tall { 42 } else { 30 };
        let ruler_h = if tall { 29 } else { 19 };
        let foot = if tall { 26 } else { 18 };
        let bar = y + transport;
        let ruler = bar + row;
        let lane = ruler + ruler_h;
        let end = h - foot;
        let mid = lane + (end - lane) * 57 / 100;
        let cy = y + transport / 2;
        let center = w / 2;
        self.button(a, Play, center, cy);
        self.deck_key(
            a,
            rect(center - 58, cy - 12, 31, 24),
            Reverse,
            "",
            &[65, 67, 71, 79, 71, 67, 65],
            TEXT,
        );
        self.deck_key(
            a,
            rect(center + 27, cy - 12, 31, 24),
            Step,
            "",
            &[65, 97, 113, 121, 113, 97, 65],
            TEXT,
        );
        self.bitmap(14, cy - 4, &stamp(a.editor.seq.at), 1, MINT);
        self.bitmap(
            92,
            cy - 4,
            &format!("/ {}", clock(a.editor.seq.total())),
            1,
            DIM,
        );
        self.button(a, Mute, w - 133, cy);
        self.slider(
            a,
            Vol,
            rect(w - 115, cy - 11, 60, 22),
            if a.muted { 0. } else { a.volume as f64 / 100. },
        );
        self.button(a, Full, w - 24, cy);
        self.fill(0, bar, w, row, 0x191c2b);
        self.fill(0, bar, w, 1, INK);
        let ky = bar + (row - 24) / 2;
        if draft {
            self.fill(12, ky, w - 98, 24, INK);
            self.label(
                rect(18, ky, w - 110, 24),
                &format!("{}_", a.editor.draft.as_deref().unwrap()),
                14,
                TEXT,
                false,
            );
            self.deck_key(a, rect(w - 78, ky, 65, 24), Edit(Done), "Done", &[], MINT)
        } else {
            let mut x = 10;
            for (op, label, icon, color) in [
                (Split, "Split", &[99, 85, 34, 28, 34, 65, 65][..], GOLD),
                (In, "In", &[60, 32, 32, 47, 32, 32, 60], MINT),
                (Out, "Out", &[30, 2, 2, 122, 2, 2, 30], MINT),
                (Delete, "Delete", &[28, 127, 34, 42, 42, 34, 62], 0xff9688),
                (Text, "Text", &[127, 73, 8, 8, 8, 8, 28], GOLD),
                (Undo, "Undo", &[16, 32, 126, 33, 17, 1, 14], TEXT),
            ] {
                let width = if wide {
                    if op == Delete {
                        87
                    } else {
                        74
                    }
                } else {
                    if op == Delete {
                        60
                    } else {
                        54
                    }
                };
                self.deck_key(
                    a,
                    rect(x, ky, width, 24),
                    Edit(op),
                    label,
                    if wide { icon } else { &[] },
                    color,
                );
                x += width + if wide { 7 } else { 4 };
                if wide && matches!(op, Delete | Text) {
                    x += 12
                }
            }
            if let Some(i) = a.editor.seq.cue {
                let pixel = a.editor.seq.cues[i].pixel;
                self.deck_key(
                    a,
                    rect(w - 109, ky, 98, 24),
                    Edit(Font),
                    if pixel { "Font  Pixel" } else { "Font  Plain" },
                    &[],
                    GOLD,
                )
            } else if !a.editor.seq.clips.is_empty() {
                self.deck_key(
                    a,
                    rect(w - 109, ky, 98, 24),
                    Edit(Clear),
                    "Clear all",
                    &[],
                    DIM,
                )
            }
        }
        let left = if wide { 101 } else { 55 };
        let e = &mut a.editor;
        e.inset = left - 10;
        e.width = (w - left - 13).max(1);
        let s = &e.seq;
        let t = e.px(s.at);
        self.fill(0, ruler, w, end - ruler, BG);
        self.fill(0, lane, left - 5, end - lane, 0x191c2b);
        self.fill(0, mid - 1, w, 1, INK);
        self.fill(left, lane, w - left - 12, mid - lane - 2, 0x191c2b);
        self.fill(left, mid + 2, w - left - 12, end - mid - 4, 0x191c2b);
        for (cy, label, icon, col) in [
            (
                (lane + mid) / 2,
                "VIDEO",
                &[511, 341, 511, 257, 257, 257, 511, 341, 511][..],
                MINT,
            ),
            ((mid + end) / 2, "TEXT", &[127, 73, 8, 8, 8, 8, 28], GOLD),
        ] {
            self.icon(if wide { 21 } else { left / 2 }, cy, icon, col);
            if wide {
                self.label(rect(38, cy - 10, 55, 20), label, 13, DIM, false)
            }
        }
        if !draft {
            a.hits
                .push((rect(left, ruler, e.width, ruler_h), Edit(Ruler)))
        }
        let divisions = (e.width / 140).clamp(3, 12);
        for i in 0..=divisions * 10 {
            let x = left + i * e.width / (divisions * 10);
            let major = i % 10 == 0;
            let ht = if major {
                7
            } else if i % 5 == 0 {
                5
            } else {
                2
            };
            self.fill(x, lane - ht - 1, 1, ht, if major { DIM } else { EDGE });
            if major {
                let time = s.total() * i as i64 / (divisions * 10) as i64;
                self.bitmap(
                    x.min(w - 61),
                    ruler + if tall { 6 } else { 2 },
                    &clock(time),
                    1,
                    DIM,
                );
            }
        }
        let mut offset = 0;
        for (i, c) in s.clips.iter().enumerate() {
            let l = e.px(offset);
            offset += c.len();
            let r = e.px(offset);
            let selected = i == s.selected;
            let col = if selected {
                MINT
            } else {
                [0x9cb2fa, 0xe1a0bd, 0xf1c585][i % 3]
            };
            let width = (r - l - 2).max(1);
            let height = mid - lane - 2;
            if !draft {
                a.hits
                    .push((rect(l, lane, (r - l).max(1), height), Edit(Track(i))))
            }
            self.fill(
                l,
                lane,
                width,
                height,
                if selected { 0x205446 } else { 0x34394f },
            );
            self.fill(l, lane, width, 2, col);
            self.fill(l, lane, 1, height, col);
            self.fill(
                l,
                lane + height - 1,
                width,
                1,
                if a.hover == Edit(Track(i)) { GOLD } else { col },
            );
            if height >= 46 {
                for dx in (5..width - 7).step_by(12) {
                    self.fill(l + dx, lane + 6, 6, 3, INK);
                    self.fill(l + dx, lane + height - 8, 6, 3, INK)
                }
            }
            if width > 36 {
                let cy = lane + height / 2;
                self.label(
                    rect(
                        l + 9,
                        cy - 9,
                        width - 18 - if width > 231 { 85 } else { 0 },
                        18,
                    ),
                    &format!("{:02}  {}", i + 1, title(&c.path)),
                    13,
                    col,
                    false,
                );
                if width > 231 {
                    self.bitmap(r - 84, cy - 4, &stamp(c.len()), 1, TEXT)
                }
            }
        }
        if s.clips.is_empty() {
            self.label(
                rect(left, lane, e.width, mid - lane),
                "Drop video files here",
                13,
                MINT,
                true,
            )
        }
        if s.cues.is_empty() {
            self.label(
                rect(left, mid, e.width, end - mid),
                "Choose Text to add a caption",
                13,
                DIM,
                true,
            )
        }
        for i in (0..s.cues.len()).filter(|&i| Some(i) != s.cue).chain(s.cue) {
            let c = &s.cues[i];
            let l = e.px(c.start);
            let r = e.px(c.end);
            let col = if Some(i) == s.cue { GOLD } else { 0xc29aff };
            let height = (end - mid - 5).max(10);
            self.fill(l, mid + 2, (r - l).max(1), height, 0x493751);
            self.fill(l, mid + 2, (r - l).max(1), 1, col);
            if r - l > 28 {
                self.label(
                    rect(l + 10, mid + 2, r - l - 20, height),
                    &c.text,
                    13,
                    col,
                    false,
                )
            }
            if !draft {
                a.hits
                    .push((rect(l, mid, (r - l).max(3), end - mid), Edit(Cue(i, 0))))
            }
            for (x, edge) in [(l, -1), (r, 1)] {
                self.fill(x - 2, mid + 2, 4, height, col);
                self.fill(x - 1, (mid + end) / 2 - 4, 1, 8, INK);
                if !draft {
                    a.hits.push((
                        rect(if edge < 0 { x - 6 } else { x - 2 }, mid, 9, end - mid),
                        Edit(Cue(i, edge)),
                    ))
                }
            }
        }
        self.fill(t, lane - 6, 1, end - lane + 5, GOLD);
        self.icon(t, lane - 6, &[511, 511, 254, 124, 56, 16], GOLD);
        if let Some((_, Track(_), _)) = &e.drag {
            let pos = e.px(e.time(a.pointer_x));
            self.fill(pos - 1, lane, 3, mid - lane, TEXT)
        }
        let msg = if draft {
            "Enter to save   Esc to cancel".into()
        } else if !e.status.is_empty() {
            e.status.clone()
        } else if let Some(i) = s.cue {
            let c = &s.cues[i];
            format!("{} - {}    Drag ends to trim", stamp(c.start), stamp(c.end))
        } else {
            format!(
                "{} clips    Drag to reorder    Ctrl+K to split",
                s.clips.len()
            )
        };
        self.label(rect(12, end, w - 24, foot), &msg, 13, DIM, false);
    }
}
