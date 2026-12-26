use super::*;
pub(crate) const HEAD: i32 = 28;

impl Canvas {
    // Keep file names in their original script when the pixel atlas lacks a glyph.
    pub(super) unsafe fn label(&self, r: RECT, text: &str, size: i32, color: u32, center: bool) {
        if text.chars().any(|c| c != ' ' && font::glyph(c) == [0; 7]) {
            self.unicode(r, text, size, color, center);
            return;
        }
        let cap = ((r.right - r.left) / 7).max(0) as usize;
        let mut s = text.to_string();
        if s.len() > cap {
            s.truncate(cap.saturating_sub(3));
            s.push_str("...")
        }
        let mut x = r.left
            + if center {
                (r.right - r.left - s.len() as i32 * 7) / 2
            } else {
                0
            };
        let y = (r.top + r.bottom) / 2 - 5;
        for ch in s.chars() {
            for (j, row) in font::glyph(ch).iter().enumerate() {
                let start = [0, 1, 3, 4, 6, 7, 9, 10];
                let mut i = 0;
                while i < 5 {
                    if row & (16 >> i) == 0 {
                        i += 1;
                        continue;
                    }
                    let begin = i;
                    while i < 5 && row & (16 >> i) != 0 {
                        i += 1
                    }
                    self.fill(
                        x + begin,
                        y + start[j],
                        i - begin,
                        start[j + 1] - start[j],
                        color,
                    );
                }
            }
            if ch == 'p' || ch == 'q' {
                self.fill(x + if ch == 'p' { 0 } else { 4 }, y + 10, 1, 2, color)
            }
            x += 7;
        }
    }
    pub(super) unsafe fn tape(&self, x: i32, y: i32, index: usize, watching: bool) {
        let label = [GOLD, MINT, 0xff96a9, 0xa79bf2][index % 4];
        self.fill(x, y, 31, 16, INK);
        self.fill(x + 1, y + 1, 29, 13, EDGE);
        self.fill(x + 2, y + 2, 27, 11, 0x222536);
        self.fill(x + 10, y + 3, 11, 7, label);
        self.fill(x + 11, y + 5, 8, 1, INK);
        self.fill(x + 11, y + 7, 5, 1, INK);
        for i in [x + 6, x + 24] {
            self.icon(i, y + 6, &[14, 17, 21, 17, 14], TEXT)
        }
        self.fill(x + 3, y + 12, 25, 1, if watching { MINT } else { EDGE })
    }
    pub(super) unsafe fn titlebar(&self, a: &mut App, w: i32) {
        self.fill(0, 0, w, HEAD, PANEL);
        self.fill(0, 0, w, 1, 0x777a93);
        self.fill(0, HEAD - 2, w, 1, EDGE);
        self.fill(0, HEAD - 1, w, 1, INK);
        for (x, action) in [(17, BarMenu), (w - 76, Min), (w - 48, Max), (w - 20, Close)] {
            a.hits.push((rect(x - 13, 3, 26, 22), action));
            let hot = a.hover == action;
            let down = a.pressed == action;
            let y = 14 + i32::from(down);
            if action != BarMenu || hot {
                self.bevel(rect(x - 12, 4, 24, 20), hot, down)
            }
            let (shape, color): (&[u16], u32) = match action {
                Min => (&[0, 0, 0, 0, 0, 255, 255], TEXT),
                Max if IsZoomed(a.win) != 0 => (&[127, 65, 509, 261, 263, 260, 260, 508], MINT),
                Max => (&[511, 511, 257, 257, 257, 257, 257, 511], MINT),
                Close => (
                    &[387, 198, 108, 56, 16, 56, 108, 198, 387],
                    if hot { 0xffffff } else { 0xff947d },
                ),
                _ => (
                    &[0x3ff, 0x3ff, 0, 0, 0x3ff, 0x3ff, 0, 0, 0x3ff, 0x3ff],
                    GOLD,
                ),
            };
            if action == Close && hot {
                self.fill(x - 10, 6, 20, 15, 0xaf4744)
            }
            self.icon(x, y + 1, shape, INK);
            self.icon(x, y, shape, color);
        }
        self.cat(w / 2 - 27, 13);
        self.label(rect(w / 2 - 17, 0, 56, HEAD), "Kittix", 14, TEXT, true);
    }
    unsafe fn cat(&self, x: i32, y: i32) {
        let style = THEME.with(|t| t.get());
        for (j, line) in crate::logo::PIXELS.iter().enumerate() {
            for (i, b) in line.bytes().enumerate() {
                let color = match b {
                    b'#' => INK,
                    b'g' => GOLD,
                    b'w' => TEXT,
                    b'o' => EDGE,
                    b't' => BG,
                    b'm' => MINT,
                    b'p' => GOLD,
                    _ => continue,
                };
                self.fill(x + i as i32 - 8, y + j as i32 - 8, 1, 1, color)
            }
        }
        let badge: &[u16] = match style {
            1 => &[3, 7, 6],
            2 => &[5, 7, 2],
            3 => &[7, 0, 7],
            4 => &[2, 7, 2],
            5 => &[2, 5, 2],
            6 => &[2, 6, 7],
            7 => &[6, 9, 6],
            8 => &[5, 2, 2],
            9 => &[2, 5, 5],
            10 => &[4, 2, 1],
            _ => &[6, 4, 6],
        };
        self.icon(x, y - 5, badge, MINT)
    }
    pub(super) unsafe fn menubar(&self, a: &mut App, w: i32, y: i32) {
        self.fill(0, y, w, MENU_H, 0x191c2b);
        self.fill(0, y + MENU_H - 1, w, 1, EDGE);
        let mut x = 4;
        for (i, name) in menus::LABELS.iter().enumerate() {
            let width = name.len() as i32 * 7 + 20;
            let r = rect(x, y, width, MENU_H);
            if i == 6 && a.updates.available() {
                self.fill(x + width - 6, y + 4, 4, 4, GOLD);
            }
            let hot = a.hover == Classic(i) || a.panel.menu_root == Some(i);
            if hot {
                self.fill(x, y, width, MENU_H - 1, 0x34394f);
                self.fill(x, y + MENU_H - 2, width, 1, MINT)
            }
            self.label(r, name, 14, if hot { MINT } else { TEXT }, true);
            a.hits.push((r, Classic(i)));
            x += width;
        }
        if w - x > 160 {
            if let Some(file) = a.queue.get(a.index) {
                self.label(
                    rect(x + 18, y, w - x - 25, MENU_H),
                    &title(file),
                    14,
                    DIM,
                    false,
                )
            }
        }
    }
    pub(super) unsafe fn panel(&self, a: &mut App, w: i32, top: i32, bottom: i32) -> RECT {
        let p = &mut a.panel;
        let browse = matches!(p.page, Page::Browse(_));
        let detail = matches!(p.page, Page::Plus(Tab::Search | Tab::Marks)) && bottom - top > 200;
        let large = !matches!(
            p.page,
            Page::Classic(_) | Page::Menu | Page::ClearHistory | Page::ReplaceMix
        );
        let row_h = if large && bottom - top > 400 { 30 } else { 24 };
        let width = (if large { 704 } else { 310 }).min(w - 20);
        let hero = matches!(p.page, Page::Welcome(_)) && bottom - top > 390;
        let head = if hero {
            138
        } else if browse {
            57
        } else if detail {
            114
        } else {
            32
        };
        let foot = if p.foot.is_empty() { 6 } else { 29 };
        let max_rows = ((bottom - top - head - foot - 14) / row_h).max(1) as usize;
        p.count = max_rows.min(p.rows.len().max(1));
        p.focus(p.pos);
        p.offset = p.offset.min(p.rows.len().saturating_sub(p.count));
        let height = head + foot + row_h * p.count as i32;
        let (px, py) = p.anchor.unwrap_or_else(|| {
            if large {
                ((w - width) / 2, (top + bottom - height) / 2)
            } else {
                (w - width - 8, bottom - height - 6)
            }
        });
        let x = px.clamp(4, w - width - 4);
        let y = py.clamp(top + 3, (bottom - height - 3).max(top + 3));
        let bounds = rect(x, y, width + 3, height + 3);
        p.bounds = bounds;
        a.hits.push((bounds, Inside));
        self.fill(x + 3, y + 3, width, height, INK);
        self.fill(x, y, width, height, INK);
        self.fill(x + 1, y + 1, width - 2, height - 2, EDGE);
        self.fill(x + 2, y + 2, width - 4, height - 4, 0x191c2b);
        self.fill(x + 2, y + 2, width - 4, 25, 0x34394f);
        self.fill(x + 2, y + 2, width - 4, 1, 0x717791);
        self.fill(x + 9, y + 10, 3, 9, GOLD);
        self.label(
            rect(x + 19, y + 2, width - 55, 25),
            &p.caption,
            14,
            TEXT,
            false,
        );
        if browse || matches!(p.page, Page::Queue | Page::Shelf) {
            let find = rect(x + width - 95, y + 2, 63, 25);
            a.hits.push((find, Find));
            self.label(
                find,
                "Ctrl+F",
                13,
                if a.hover == Find { GOLD } else { DIM },
                true,
            );
        }
        a.hits.push((rect(x + width - 29, y + 2, 26, 25), Dismiss));
        self.icon(
            x + width - 16,
            y + 14,
            &[65, 34, 20, 8, 20, 34, 65],
            if a.hover == Dismiss { GOLD } else { TEXT },
        );
        if hero {
            let cx = x + width / 2;
            self.fill(x + 5, y + 30, width - 10, 102, BG);
            for (i, line) in crate::logo::PIXELS.iter().enumerate() {
                for (j, b) in line.bytes().enumerate() {
                    let color = match b {
                        b'#' => INK,
                        b'g' => GOLD,
                        b'w' => TEXT,
                        b'o' => EDGE,
                        b't' => PANEL,
                        b'm' => MINT,
                        b'p' => GOLD,
                        _ => continue,
                    };
                    self.fill(cx - 132 + j as i32 * 5, y + 40 + i as i32 * 5, 5, 5, color)
                }
            }
            for (k, (dx, dy)) in [(-150, 66), (-37, 47), (143, 88), (122, 57), (-49, 108)]
                .into_iter()
                .enumerate()
            {
                self.icon(
                    cx + dx,
                    y + dy,
                    &[4, 4, 31, 4, 4],
                    if (a.tick / 5 + k as u32).is_multiple_of(3) {
                        GOLD
                    } else {
                        EDGE
                    },
                );
            }
            self.bitmap(cx - 22, y + 62, "Kittix", 2, TEXT);
            self.bitmap(
                cx - 22,
                y + 87,
                if p.page == Page::Welcome(true) {
                    "Your player, your way."
                } else {
                    "A home for movie night."
                },
                1,
                MINT,
            );
        }
        if browse {
            let path = if p.dir.as_os_str().is_empty() {
                "This PC".into()
            } else {
                p.dir.display().to_string()
            };
            self.label(rect(x + 12, y + 27, width - 24, 26), &path, 14, MINT, false)
        }
        for (j, (idx, row)) in p
            .rows
            .iter()
            .enumerate()
            .skip(p.offset)
            .take(p.count)
            .enumerate()
        {
            let ry = y + head + j as i32 * row_h;
            let r = rect(x + 5, ry, width - 10, row_h);
            a.hits.push((r, Row(idx)));
            let hot = a.hover == Row(idx);
            if hot || idx == p.pos {
                self.fill(
                    r.left,
                    ry,
                    width - 10,
                    row_h - 1,
                    if a.pressed == Row(idx) {
                        EDGE
                    } else if hot {
                        0x41465e
                    } else {
                        0x30364d
                    },
                );
                self.fill(r.left, ry, 2, row_h - 1, if hot { GOLD } else { MINT });
            }
            if let crate::panel::Cmd::RecentFile(file) = &row.cmd {
                let tint = row
                    .name
                    .bytes()
                    .fold(0usize, |sum, b| sum.wrapping_add(b as usize));
                self.tape(x + 10, ry + 4, tint, false);
                if a.settings.library.pins.contains(file) {
                    self.icon(x + 40, ry + 6, &[8, 28, 127, 62, 28, 54, 34], INK);
                    self.icon(x + 39, ry + 5, &[8, 28, 127, 62, 28, 54, 34], GOLD);
                }
                if row.marked {
                    let length = (a.settings.progress(file) * 25 / 100).max(1);
                    self.fill(x + 13, ry + 16, length, 2, MINT);
                    self.fill(x + 12 + length, ry + 16, 1, 2, TEXT)
                }
            } else if row.marked {
                self.icon(x + 16, ry + 11, &[1, 3, 70, 108, 56, 16], MINT)
            } else if row.hint == "DIR" {
                self.icon(x + 16, ry + 11, &[240, 136, 511, 257, 511, 511, 511], GOLD)
            }
            if let crate::panel::Cmd::Palette(id) = row.cmd {
                self.samples(id, x + width - 105, ry + row_h / 2);
            }
            if matches!(p.page, Page::Welcome(true)) && idx == 0 && width > 400 {
                self.samples(a.settings.library.theme, x + width - 248, ry + row_h / 2);
            }
            let hint = (row.hint.len() as i32 * 7).min(width / 2);
            self.label(
                if p.page == Page::Shelf {
                    rect(x + 49, ry, width - hint - 74, row_h)
                } else {
                    rect(x + 27, ry, width - hint - 52, row_h)
                },
                &row.name,
                14,
                if row.marked { MINT } else { TEXT },
                false,
            );
            self.label(
                rect(x + width - hint - 15, ry, hint, row_h),
                &row.hint,
                13,
                if hot { GOLD } else { DIM },
                false,
            );
        }
        let progress = match p.page {
            Page::Updates => a.updates.progress(),
            Page::Addons if a.addons.job.is_some() => Some(a.addons.percent()),
            _ => Option::None,
        };
        if let Some(progress) = progress {
            self.fill(x + 12, y + height - foot - 4, width - 24, 3, INK);
            self.fill(
                x + 12,
                y + height - foot - 4,
                (width - 24) * progress as i32 / 100,
                3,
                MINT,
            );
        }
        if p.rows.len() > p.count {
            let track = p.count as i32 * row_h;
            let thumb = (track * p.count as i32 / p.rows.len() as i32).max(6);
            let dy = (track - thumb) * p.offset as i32 / (p.rows.len() - p.count) as i32;
            self.fill(x + width - 6, y + head, 3, track, INK);
            self.fill(x + width - 6, y + head + dy, 3, thumb, GOLD)
        }
        if let Some(query) = &p.search {
            self.fill(x + 5, y + height - foot, width - 10, foot - 4, INK);
            let suffix = if p.found { "F3 next" } else { "No match" };
            self.label(
                rect(x + 12, y + height - foot, width - 110, foot - 4),
                &format!("Find  {query}_"),
                14,
                MINT,
                false,
            );
            self.label(
                rect(x + width - 84, y + height - foot, 78, foot - 4),
                suffix,
                13,
                GOLD,
                true,
            );
        } else if !p.foot.is_empty() {
            self.label(
                rect(x + 12, y + height - foot, width - 24, foot),
                &p.foot,
                13,
                DIM,
                false,
            )
        }
        if detail {
            self.detail(a, x + 7, y + 30, width - 14)
        }
        bounds
    }
}
