use super::*;
use crate::panel::Cmd;
impl Canvas {
    unsafe fn photo(&self, data: &[u8], r: RECT) {
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
        bi.bmiHeader.biWidth = thumb::W;
        bi.bmiHeader.biHeight = -thumb::H;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        StretchDIBits(
            self.0,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0,
            0,
            thumb::W,
            thumb::H,
            data.as_ptr() as _,
            &bi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
    pub(super) unsafe fn detail(&self, a: &mut App, x: i32, y: i32, w: i32) {
        let Some(row) = a.panel.rows.get(a.panel.pos) else {
            return;
        };
        let (p, t, note) = match row.cmd {
            Cmd::Do(Feature::Jump(n)) => {
                let Some(l) = a.plus.dialogue.lines().get(n) else {
                    return;
                };
                let Some(f) = a.queue.get(a.index) else {
                    return;
                };
                (f, l.start, l.text.as_str())
            }
            Cmd::Do(Feature::PlayMark(n)) => {
                let Some(m) = a.settings.library.archive.marks.get(n) else {
                    return;
                };
                (
                    &m.path,
                    m.time,
                    if m.note.is_empty() {
                        m.name.as_str()
                    } else {
                        m.note.as_str()
                    },
                )
            }
            _ => return,
        };
        self.fill(x, y, w, 77, INK);
        if let Some(data) = a.plus.art.image(p, t) {
            self.photo(data, rect(x + 4, y + 3, 128, 72))
        }
        self.label(
            rect(x + 144, y + 4, w - 150, 20),
            &format!("{}   {}", clock(t), title(p)),
            13,
            MINT,
            false,
        );
        self.lines(rect(x + 144, y + 25, w - 153, 49), note, 16, TEXT)
    }
    unsafe fn lines(&self, r: RECT, s: &str, sz: i32, color: u32) {
        let font = CreateFontW(-sz, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 4, 0, w!("Segoe UI"));
        let old = SelectObject(self.0, font);
        SetTextColor(self.0, rgb(color));
        SetBkMode(self.0, TRANSPARENT as i32);
        DrawTextW(
            self.0,
            wide(s).as_ptr(),
            -1,
            &mut r.clone(),
            DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS,
        );
        SelectObject(self.0, old);
        DeleteObject(font);
    }
    pub(super) unsafe fn study_text(
        &self,
        a: &App,
        w: i32,
        top: i32,
        bottom: i32,
    ) -> [[i32; 4]; 2] {
        let mut holes = [[0; 4]; 2];
        let d = &a.plus.dialogue;
        if d.native.is_none() && (d.replay.is_none() || a.player.tracks(true).0 >= 0) {
            return holes;
        }
        let time = a.dialogue_time();
        let r = &a.settings.library.reading;
        for (j, track) in [Some(d.primary), d.secondary].iter().enumerate() {
            if j == 1 && d.native.is_none() {
                continue;
            }
            let Some(t) = track.and_then(|i| d.tracks.get(i)) else {
                continue;
            };
            let Some(i) = t.lines.partition_point(|l| l.start <= time).checked_sub(1) else {
                continue;
            };
            let line = &t.lines[i];
            if time >= line.end {
                continue;
            }
            let text = &line.text;
            let size = (w / 45).clamp(17, 36) + [0, 5, -3][r.size[j] % 3];
            let width = ((text.chars().count() as i32 * size * 3 / 5) + 36).min(w - 32);
            let height = if width == w - 32 {
                size * 3 + 14
            } else {
                size + 16
            };
            let pos = match r.position[j] % 4 {
                0 => {
                    if j == 0 {
                        3
                    } else {
                        1
                    }
                }
                n => n,
            };
            let mut y = match pos {
                1 => top + 14,
                2 => (top + bottom - height) / 2,
                _ => bottom - height - 14,
            };
            if j == 1
                && holes[0][3] > 0
                && y < holes[0][3] + top + 4
                && y + height > holes[0][1] + top - 4
            {
                y = if pos == 3 {
                    holes[0][1] + top - height - 4
                } else {
                    holes[0][3] + top + 4
                };
            }
            y = y.max(top);
            let x = (w - width) / 2;
            self.fill(x, y, width, height, INK);
            let color = [if j == 0 { TEXT } else { MINT }, 0xffffff, GOLD, MINT][r.color[j] % 4];
            self.fill(x, y, 3, height, color);
            let font = CreateFontW(-size, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 4, 0, w!("Segoe UI"));
            let old = SelectObject(self.0, font);
            SetTextColor(self.0, rgb(color));
            SetBkMode(self.0, TRANSPARENT as i32);
            let mut area = rect(x + 8, y + 5, width - 16, height - 8);
            DrawTextW(
                self.0,
                wide(text).as_ptr(),
                -1,
                &mut area,
                DT_CENTER | DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
            SelectObject(self.0, old);
            DeleteObject(font);
            holes[j] = [x, y - top, x + width, y + height - top]
        }
        holes
    }
    pub(super) unsafe fn collection(&self, a: &mut App, w: i32, top: i32, bottom: i32) -> RECT {
        let bounds = rect(0, top, w, bottom - top);
        a.hits.push((bounds, Inside));
        a.panel.bounds = bounds;
        self.fill(0, top, w, bottom - top, BG);
        self.fill(0, top, w, 43, PANEL);
        let compact = w < 730;
        let left = if compact { 10 } else { 22 };
        let y = top + 8;
        self.deck_key(
            a,
            rect(left, y, 79, 26),
            Dismiss,
            "Player",
            &[8, 16, 32, 127, 32, 16, 8],
            MINT,
        );
        if !compact {
            self.label(
                rect(119, y, w - 510, 26),
                "TAPE COLLECTION",
                14,
                GOLD,
                false,
            )
        }
        for (i, (name, f)) in [
            ("+ Add", Feature::Browse),
            ("Browse", Feature::Show(Tab::Groups)),
            ("Continue", Feature::Continue),
            ("Random", Feature::Random),
        ]
        .into_iter()
        .enumerate()
        {
            self.deck_key(
                a,
                rect(w - 348 + i as i32 * 84, y, 80, 26),
                Plus(f),
                name,
                &[],
                if i == 3 { GOLD } else { TEXT },
            )
        }
        let cols = ((w - 2 * left) / 184).clamp(2, 8) as usize;
        let rows = ((bottom - top - 96) / 155).max(1) as usize;
        let card = (w - left * 2) / cols as i32;
        let height = ((bottom - top - 96) / rows as i32).clamp(95, 206);
        let p = &mut a.panel;
        let x = &mut a.plus;
        x.columns = cols;
        p.count = cols * rows;
        if p.pos < x.offset {
            x.offset = p.pos / cols * cols
        }
        if p.pos >= x.offset + p.count {
            x.offset = (p.pos / cols + 1 - rows) * cols
        }
        x.offset = (x.offset / cols * cols).min(x.paths.len().saturating_sub(1) / cols * cols);
        p.offset = x.offset;
        let n = x.paths.len();
        self.label(
            rect(left + 5, top + 43, w - 2 * left - 10, 27),
            &format!(
                "{}   /   {} tapes",
                if p.caption == "Tape Collection" {
                    "All tapes"
                } else {
                    &p.caption
                },
                n
            ),
            14,
            MINT,
            false,
        );
        if n == 0 {
            self.label(
                rect(10, top + 84, w - 20, 25),
                "No tapes here. Add a folder or browse all tapes.",
                13,
                DIM,
                true,
            )
        }
        for (j, f) in x.paths.iter().skip(x.offset).take(p.count).enumerate() {
            let i = x.offset + j;
            let l = left + (j % cols) as i32 * card + 4;
            let t = top + 72 + (j / cols) as i32 * height;
            let width = card - 9;
            let hot = a.hover == Row(i) || i == p.pos;
            let accent = if hot {
                GOLD
            } else {
                [MINT, 0xc7aaf2, 0xe497af, GOLD][i % 4]
            };
            a.hits.push((rect(l, t, width, height - 7), Row(i)));
            self.fill(l, t, width, height - 7, if hot { GOLD } else { EDGE });
            self.fill(
                l + 1,
                t + 1,
                width - 2,
                height - 9,
                if hot { 0x34394f } else { PANEL },
            );
            let h = (height - 61).min((width - 12) * 9 / 16);
            let pw = h * 16 / 9;
            self.fill(l + 5, t + 5, width - 10, h, INK);
            if let Some(data) = x.art.image(f, a.settings.resume(f).max(3000)) {
                self.photo(data, rect(l + (width - pw) / 2, t + 5, pw, h))
            } else {
                self.tape(l + width / 2 - 15, t + h / 2 - 3, i, false)
            }
            self.fill(l + width - 50, t + 8, 41, 14, INK);
            self.bitmap(l + width - 46, t + 11, &format!("#{:03}", i + 1), 1, accent);
            self.fill(l + 6, t + 8, 3, h - 6, accent);
            self.fill(l + 11, t + 8, 1, h - 6, INK);
            let pinned = a.settings.library.pins.contains(f);
            let watched = a.settings.library.archive.watched.contains(f);
            self.fill(l + 5, t + 5 + h, width - 10, 3, EDGE);
            let progress = if watched { 100 } else { a.settings.progress(f) };
            self.fill(l + 5, t + 5 + h, (width - 10) * progress / 100, 3, accent);
            self.label(
                rect(l + 8, t + h + 10, width - 16, 18),
                &title(f),
                13,
                TEXT,
                false,
            );
            let label = if watched {
                "Watched".into()
            } else if progress > 0 {
                clock(a.settings.resume(f))
            } else {
                ext(f).to_uppercase()
            };
            self.label(
                rect(l + 47, t + h + 27, width - 87, 16),
                &label,
                13,
                accent,
                false,
            );
            self.tape(l + 8, t + h + 27, i, progress > 0);
            if pinned {
                self.fill(l + 13, t + 8, 15, 14, INK);
                self.icon(l + 20, t + 15, &[8, 28, 127, 62, 28, 54, 34], GOLD)
            }
            let detail = rect(l + width - 36, t + h + 25, 30, 18);
            a.hits.push((detail, Plus(Feature::Show(Tab::Entry(i)))));
            self.label(
                detail,
                "...",
                14,
                if a.hover == Plus(Feature::Show(Tab::Entry(i))) {
                    GOLD
                } else {
                    TEXT
                },
                true,
            )
        }
        self.label(
            rect(left + 5, bottom - 24, w - 2 * left - 10, 22),
            &p.foot,
            13,
            DIM,
            false,
        );
        bounds
    }
}
