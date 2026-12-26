mod archive;
mod chrome;
mod deck;
mod skins;
mod timeline;
use super::*;
pub(crate) use chrome::HEAD;
pub(crate) use skins::NAMES;
pub(super) use timeline::editor_height;
pub(crate) mod font;
mod idle;
pub(crate) const MENU_H: i32 = 22;
const MINT: u32 = 0x91f1ce;
const INK: u32 = 0x0a0e19;
pub(super) const BAR: i32 = 52;
const BG: u32 = 0x10121d;
const PANEL: u32 = 0x252839;
const EDGE: u32 = 0x515772;
const TEXT: u32 = 0xe1e4ea;
const DIM: u32 = 0xa7adbb;
const GOLD: u32 = 0xffbc67;
pub(super) unsafe fn client_height(win: HWND) -> i32 {
    let mut r = zeroed();
    GetClientRect(win, &mut r);
    r.bottom
}
thread_local! {static THEME:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
fn rgb(c: u32) -> u32 {
    let palette = THEME.with(|v| v.get());
    let color = if palette == 0 {
        c
    } else {
        let row = match palette {
            1 => [
                0x101d19, 0x21352d, 0x526e57, 0xd2e98c, 0xffcd87, 0x182a22, 0x314b3b, 0x3f5c47,
                0x112721,
            ],
            2 => [
                0x261823, 0x41283b, 0x885572, 0xff9bb4, 0xffe0ab, 0x311f2e, 0x55344a, 0x71425d,
                0x302031,
            ],
            4..=10 => skins::palette(palette),
            _ => [
                0x21162f, 0x392044, 0x895678, 0xff9866, 0x78e4fa, 0x281934, 0x542a53, 0x69385c,
                0x182139,
            ],
        };
        match c {
            0x995046 | 0x285055 | 0x507270 | 0x417d71 if palette < 7 => row[2],
            0x502f38 | 0x193337 | 0x171924 | 0x1b3c40 if palette < 7 => row[5],
            0xe68a50 | 0xb6534a if palette < 7 => row[7],
            0xffda8b | 0xffe7ad | 0xffefbd if palette < 7 => row[4],
            0x995046 | 0x285055 | 0x507270 | 0x417d71 if palette >= 7 => row[2],
            0x502f38 | 0x193337 | 0x171924 if palette >= 7 => row[5],
            0xe68a50 if palette >= 7 => match palette {
                7 => 0xe68b38,
                8 => 0x6ea44d,
                9 => 0xc4426a,
                _ => 0x7873cd,
            },
            0xffda8b | 0xffe7ad | 0xffefbd if palette >= 7 => match palette {
                7 => 0xffedac,
                8 => 0xe9ffc4,
                9 => 0xffdee4,
                _ => 0xd8f2ff,
            },
            0x1b3c40 | 0x20212e | 0x35394f if palette >= 7 => row[1],
            0x53546a | 0x8c765e | 0x686780 | 0x41455b | 0x747993 if palette >= 7 => row[2],
            0x205446 if palette >= 4 => row[7],
            0xd47942 | 0xc87544 if palette >= 4 => row[3],
            0xffd888 | 0xffedb4 if palette >= 4 => row[4],
            0x51998d if palette >= 4 => row[2],
            0x777a93 | 0x60637b if palette >= 4 => row[2],
            BG => row[0],
            PANEL => row[1],
            EDGE => row[2],
            GOLD => row[3],
            MINT => row[4],
            0x191c2b => row[5],
            0x34394f | 0x30364d | 0x373c52 => row[6],
            0x41465e | 0x4b5069 => row[7],
            0x12242b => row[8],
            _ => c,
        }
    };
    color.swap_bytes() >> 8
}
pub(crate) fn frame_colors(id: usize) -> (u32, u32) {
    let old = THEME.with(|t| t.replace(id));
    let to_rgb = |color| (rgb(color) << 8).swap_bytes();
    let colors = (to_rgb(GOLD), to_rgb(MINT));
    THEME.with(|t| t.set(old));
    colors
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn time_text(now: i64, len: i64, width: i32) -> String {
    let time = |t| {
        let s = clock(t);
        if len.max(now) < 3_600_000 {
            s[3..].to_owned()
        } else {
            s
        }
    };
    let pair = format!("{} / {}", time(now), time(len));
    if pair.len() as i32 * 7 > width {
        time(now)
    } else {
        pair
    }
}
#[test]
fn compact_timestamps() {
    assert_eq!(time_text(12000, 72000, 115), "00:12 / 01:12");
    assert_eq!(time_text(3723000, 7200000, 115), "01:02:03");
    assert_eq!(time_text(3723000, 7200000, 400), "01:02:03 / 02:00:00");
}
struct Canvas(HDC);
impl Canvas {
    unsafe fn fill(&self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        SetDCBrushColor(self.0, rgb(c));
        FillRect(self.0, &rect(x, y, w, h), GetStockObject(DC_BRUSH) as _);
    }
    unsafe fn unicode(&self, r: RECT, s: &str, size: i32, c: u32, center: bool) {
        let f = CreateFontW(-size, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 3, 0, w!("Segoe UI"));
        let old = SelectObject(self.0, f);
        SetTextColor(self.0, rgb(c));
        SetBkMode(self.0, TRANSPARENT as i32);
        DrawTextW(
            self.0,
            wide(s).as_ptr(),
            -1,
            &mut r.clone(),
            DT_SINGLELINE
                | DT_VCENTER
                | DT_END_ELLIPSIS
                | DT_NOPREFIX
                | if center { DT_CENTER } else { 0 },
        );
        SelectObject(self.0, old);
        DeleteObject(f);
    }
    // One bit per physical pixel. Hit targets stay larger than the glyphs.
    unsafe fn icon(&self, x: i32, y: i32, rows: &[u16], color: u32) {
        let width = 16 - rows.iter().max().unwrap_or(&0).leading_zeros() as i32;
        for (j, row) in rows.iter().enumerate() {
            for i in 0..width {
                if row & (1 << (width - 1 - i)) != 0 {
                    self.fill(
                        x - width / 2 + i,
                        y - rows.len() as i32 / 2 + j as i32,
                        1,
                        1,
                        color,
                    )
                }
            }
        }
    }
    unsafe fn bevel(&self, r: RECT, hot: bool, pressed: bool) {
        let (x, y, w, h) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
        self.fill(x + 2, y, w - 4, h, INK);
        self.fill(x, y + 2, w, h - 4, INK);
        self.fill(
            x + 1,
            y + 2,
            w - 2,
            h - 5,
            if pressed {
                0x1a1e2b
            } else if hot {
                0x4b5069
            } else {
                0x373c52
            },
        );
        self.fill(
            x + 2,
            y + 1,
            w - 4,
            1,
            if pressed {
                INK
            } else if hot {
                0xa1b1cd
            } else {
                0x747993
            },
        );
        self.fill(x + 1, y + 2, 1, h - 6, if pressed { INK } else { EDGE });
        self.fill(
            x + 2,
            y + h - 3,
            w - 4,
            1,
            if pressed { EDGE } else { 0x1a1c2a },
        );
    }
    unsafe fn button(&self, a: &mut App, action: Act, x: i32, y: i32) {
        let hot = a.hover == action;
        let down = a.pressed == action;
        let r = rect(x - 14, y - 14, 28, 28);
        a.hits.push((r, action));
        let key = action == Play || hot || down;
        if key {
            self.bevel(rect(x - 13, y - 12, 26, 25), hot, down)
        }
        let glyph: &[u16] = match action {
            Play if a.active && a.player.state() != 4 => &[0x1c7; 12],
            Play => &[
                0x300, 0x380, 0x3e0, 0x3f8, 0x3fe, 0x3ff, 0x3fe, 0x3f8, 0x3e0, 0x380, 0x300,
            ],
            Prev => &[0x303, 0x30f, 0x33f, 0x3ff, 0x3ff, 0x33f, 0x30f, 0x303],
            Next => &[0x303, 0x3c3, 0x3f3, 0x3ff, 0x3ff, 0x3f3, 0x3c3, 0x303],
            Stop => &[0xff; 8],
            Full if a.full => &[0x108, 0x108, 0xf0f, 0, 0, 0, 0, 0xf0f, 0x108, 0x108],
            Full => &[0xf0f, 0xf0f, 0xc03, 0xc03, 0, 0, 0xc03, 0xc03, 0xf0f, 0xf0f],
            List => &[0xcff, 0xcff, 0, 0, 0xcff, 0xcff, 0, 0, 0xcff, 0xcff],
            More => &[0x666; 2],
            Mute if a.muted || a.volume == 0 => &[
                0x080, 0x180, 0x391, 0xf8a, 0xf84, 0xf8a, 0xf91, 0x380, 0x180, 0x080,
            ],
            Mute => &[
                0x084, 0x182, 0x391, 0xf89, 0xf89, 0xf89, 0xf89, 0x391, 0x182, 0x084,
            ],
            Sub => &[
                0x3fff, 0x2001, 0x2001, 0x2739, 0x2421, 0x2421, 0x2739, 0x2001, 0x2001, 0x3fff,
            ],
            _ => &[],
        };
        let id = a.settings.library.theme;
        let on = match action {
            Play => a.active && a.player.state() != 4,
            Full => a.full,
            Mute => a.muted || a.volume == 0,
            _ => false,
        };
        let glyph_extra = skins::sprite(id, action, on);
        let glyph = glyph_extra.as_deref().unwrap_or(glyph);
        let color = if action == Play || down {
            GOLD
        } else if hot {
            0xffffff
        } else if matches!(action, Prev | Next | Stop | Sub) && !a.active && a.queue.is_empty() {
            0x777e8a
        } else {
            TEXT
        };
        let y = y + i32::from(down) - i32::from(hot && !down);
        let x = x + i32::from(hot && action == Next) - i32::from(hot && action == Prev);
        self.icon(x, y + 2, glyph, INK);
        self.icon(
            x,
            y + 1,
            glyph,
            if id > 0 {
                EDGE
            } else if action == Play {
                0xbd6739
            } else {
                0x626782
            },
        );
        self.icon(x, y, glyph, color);
        if id > 0 {
            return;
        }
        match action {
            Play => {
                self.fill(x - 4, y - 4, 1, 7, 0xffe49c);
                self.fill(x - 3, y - 3, 1, 1, 0xffedcd)
            }
            Mute if !a.muted && a.volume > 0 => {
                self.fill(x - 5, y - 1, 2, 3, MINT);
                if hot && a.tick % 6 < 3 {
                    self.fill(x + 8, y - 2, 1, 4, MINT);
                }
            }
            Full if !a.full => {
                for i in [x - 6, x + 4] {
                    self.fill(i, y - 5, 2, 1, if hot { GOLD } else { MINT })
                }
            }
            List => {
                for dy in [-4, 0, 4] {
                    self.fill(x - 6, y + dy, 2, 2, GOLD)
                }
            }
            More if hot => self.fill(x - 5 + (a.tick / 2 % 3) as i32 * 4, y - 1, 2, 2, GOLD),
            _ => {}
        }
    }
    unsafe fn slider(&self, a: &mut App, action: Act, r: RECT, value: f64) {
        a.hits.push((r, action));
        let width = r.right - r.left;
        let pos = (width as f64 * value.clamp(0., 1.)).round() as i32;
        let y = (r.top + r.bottom) / 2;
        let hot = a.hover == action || a.pressed == action;
        let x = r.left;
        let seek = action == Seek;
        let tint = if seek { GOLD } else { MINT };
        self.fill(x - 1, y - 3, width + 2, 7, INK);
        self.fill(x, y + 4, width, 1, EDGE);
        if seek {
            self.fill(x, y - 1, width, 3, 0x35394f);
            for i in (0..width).step_by(8) {
                self.fill(x + i, y, 2, 1, 0x686780)
            }
            self.fill(x, y - 1, pos, 3, 0xd47942);
            self.fill(x, y - 1, pos, 1, 0xffd888);
            for t in [a.loop_a, a.loop_b].into_iter().flatten() {
                let px = x + (t * width as i64 / a.player.length().max(1)) as i32;
                self.fill(px - 1, y - 5, 3, 11, 0xff947d);
            }
            if !a.chapters.is_empty() {
                let len = a.player.length().max(1);
                for (t, _) in &a.chapters {
                    let px = x + (t.clamp(&0, &len) * width as i64 / len) as i32;
                    self.fill(px, y - 2, 2, 5, MINT);
                }
            }
        } else {
            for i in (0..width - 1).step_by(4) {
                self.fill(
                    x + i,
                    y - 2,
                    3,
                    5,
                    if i < pos { 0x51998d } else { 0x41455b },
                );
                self.fill(x + i, y - 2, 3, 3, if i < pos { tint } else { EDGE });
            }
        }
        if seek || hot {
            let p = x + pos;
            let y = y + i32::from(a.pressed == action);
            if seek && a.settings.library.theme > 0 {
                self.handle(a.settings.library.theme, p, y, hot);
                return;
            }
            self.fill(p - 6, y - 4, 13, 9, INK);
            self.fill(p - 4, y - 6, 9, 13, INK);
            self.fill(p - 5, y - 3, 11, 7, if hot { TEXT } else { tint });
            self.fill(p - 4, y - 4, 9, 9, if hot { TEXT } else { tint });
            self.fill(p - 4, y - 4, 9, 1, 0xffedb4);
            self.fill(p - 4, y + 4, 9, 1, 0xc87544);
            for d in [-2, 1] {
                self.fill(p + d, y - 2, 1, 5, 0x754034);
                self.fill(p + d + 1, y - 2, 1, 5, 0xffdf9a)
            }
        }
    }
    unsafe fn controls(&self, a: &mut App, w: i32, top: i32) {
        self.fill(0, top, w, BAR, PANEL);
        self.fill(0, top, w, 1, 0x60637b);
        self.fill(0, top + BAR - 2, w, 1, 0x171929);
        self.fill(0, top + BAR - 1, w, 1, INK);
        let centered = a.settings.library.center;
        let offset = if centered {
            (w / 2 - 66).min(w - 348).max(0)
        } else {
            0
        };
        let tx = if centered { 10 } else { 135 };
        let space = if centered { offset - 12 } else { w - 361 };
        for i in [offset + 126, w - 124] {
            self.fill(i, top + 24, 1, 17, INK);
            self.fill(i + 1, top + 24, 1, 17, EDGE);
        }
        let len = a.player.length();
        let now = if a.preview >= 0 {
            a.preview
        } else {
            a.player.time()
        };
        self.slider(
            a,
            Seek,
            rect(12, top, w - 24, 16),
            now as f64 / len.max(1) as f64,
        );
        let y = top + 32;
        for (x, cmd) in [
            (22, Play),
            (53, Prev),
            (81, Stop),
            (109, Next),
            (w - 206, Mute),
            (w - 109, Sub),
            (w - 80, List),
            (w - 51, More),
            (w - 21, Full),
        ] {
            self.button(
                a,
                cmd,
                if matches!(cmd, Play | Prev | Stop | Next) {
                    x + offset
                } else {
                    x
                },
                y,
            );
        }
        self.slider(
            a,
            Vol,
            rect(w - 188, y - 10, 58, 20),
            if a.muted { 0. } else { a.volume as f64 / 100. },
        );
        if a.active {
            a.hits
                .push((rect(tx, y - 12, space, 24), Plus(Feature::Finish)))
        }
        let info = if a.capture.recording.is_some() && !a.capture.open {
            format!("REC {}", clock(a.player.time() - a.capture.started))
        } else if a.hover == Seek && a.preview < 0 && len > 0 {
            let at = (a.pointer_x - 12).clamp(0, w - 24) as i64 * len / i64::from(w - 24);
            format!("Seek {}", clock(at))
        } else if a.shown.elapsed().as_secs() < 3 && !a.message.is_empty() && a.preview < 0 {
            a.message.clone()
        } else if a.hover == Vol || a.pressed == Vol {
            format!("Volume {}%", a.volume)
        } else {
            if a.plus.finish && len > 0 {
                extras::finish(len - now, if a.plus.fast { 2.0 } else { RATES[a.rate] })
            } else {
                time_text(now, len, space)
            }
        };
        if info.len() as i32 * 6 + 17 <= space
            && info
                .chars()
                .all(|ch| ch.is_ascii_digit() || " :/".contains(ch))
        {
            let width = info.len() as i32 * 6 + 17;
            self.fill(tx, y - 9, width, 19, INK);
            self.fill(tx, y + 10, width, 1, EDGE);
            self.fill(tx + 1, y - 8, width - 2, 17, 0x12242b);
            self.bitmap(tx + 9, y - 3, &info, 1, 0x205446);
            self.bitmap(tx + 9, y - 4, &info, 1, MINT);
        } else {
            self.label(rect(tx + 2, y - 11, space, 22), &info, 13, DIM, false);
        }
    }
}
pub(super) fn control_span(w: i32, floating: bool) -> (i32, i32) {
    let width = if floating {
        (w - 48).clamp(492, 844).min(w)
    } else {
        w
    };
    ((w - width) / 2, width)
}
pub(super) unsafe fn paint(a: &mut App) {
    let mut ps = zeroed();
    let dc = GetDC(a.win);
    let mut area = zeroed();
    GetClientRect(a.win, &mut area);
    let (w, h) = (area.right, area.bottom);
    if w < 100 || h < 100 {
        ReleaseDC(a.win, dc);
        ValidateRect(a.win, null_mut());
        return;
    }
    THEME.with(|t| t.set(a.settings.library.theme));
    let video = a.active && a.player.video();
    let editing = a.editor.open && !a.view.mini;
    let head = if a.full || a.view.mini {
        0
    } else {
        HEAD + MENU_H
    };
    let floating = a.full && video && !editing;
    let hidden = a.view.mini && video || a.idle_fullscreen();
    let (left, width) = control_span(w, floating);
    let extra = if a.view.mini || editing {
        0
    } else {
        a.capture.height
    };
    let margin = if floating { 24 } else { 0 };
    let top = head + if editing { 42 } else { 0 };
    let bottom = if editing {
        h - editor_height(h - head)
    } else if hidden {
        h
    } else {
        h - BAR - extra - margin
    };
    let overlay_menu = a.full && !editing && !a.view.mini && !hidden;
    let header = if overlay_menu { MENU_H } else { top };
    let surface_bottom = if floating { h } else { bottom };
    let preview = video
        && !editing
        && !hidden
        && !a.panel.open()
        && a.hover == Seek
        && a.thumbs.get(a.hover_second(w)).is_some();
    let cue = if a.editor.open && video && !a.view.mini {
        let s = &a.editor.seq;
        s.cues
            .iter()
            .rev()
            .find(|c| c.start <= s.at && s.at < c.end)
            .map(|c| (c.text.clone(), c.pixel))
    } else {
        Option::None
    };
    let study = video
        && !editing
        && !a.view.mini
        && !a.panel.open()
        && !preview
        && (a.plus.dialogue.native.is_some() || a.plus.dialogue.replay.is_some());
    let compact = !study && !editing && video && !a.panel.open() && !preview && cue.is_none();
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, w, if compact { header + BAR + extra } else { h });
    let old = SelectObject(mem, bmp);
    let c = Canvas(mem);
    let mut sr = zeroed();
    GetWindowRect(a.screen, &mut sr);
    let mut p = POINT { x: 0, y: top };
    ClientToScreen(a.win, &mut p);
    if sr.left != p.x
        || sr.top != p.y
        || sr.right - sr.left != w
        || sr.bottom - sr.top != surface_bottom - top
    {
        SetWindowPos(
            a.screen,
            null_mut(),
            0,
            top,
            w,
            (surface_bottom - top).max(1),
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        );
        RedrawWindow(
            a.screen,
            null_mut(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_UPDATENOW | RDW_NOCHILDREN,
        );
    }
    if video != (GetWindowLongW(a.screen, GWL_STYLE) as u32 & WS_VISIBLE != 0) {
        ShowWindow(a.screen, if video { SW_SHOWNA } else { SW_HIDE });
    }
    a.hits.clear();
    if !video {
        c.fill(0, 0, w, bottom, BG);
        c.fill(0, 0, 1, bottom, EDGE);
        c.fill(w - 1, 0, 1, bottom, EDGE);
        SetViewportOrgEx(mem, 0, top, null_mut());
        c.idle(a, w, bottom - top);
        SetViewportOrgEx(mem, 0, 0, null_mut());
        for (r, _) in &mut a.hits {
            r.top += top;
            r.bottom += top;
        }
    }
    if !a.full && !a.view.mini {
        c.titlebar(a, w);
        c.menubar(a, w, HEAD);
    } else if overlay_menu {
        c.menubar(a, w, 0);
    }
    if editing {
        c.workspace(a, w, head, bottom, h);
    } else if !hidden {
        let start = a.hits.len();
        SetViewportOrgEx(
            mem,
            left,
            if compact { header - bottom } else { 0 },
            null_mut(),
        );
        if floating {
            a.hits.push((rect(0, bottom, width, BAR + extra), Inside));
        }
        if extra > 0 {
            c.fill(0, bottom, width, extra, PANEL);
            if a.capture.open {
                c.deck(a, width, bottom)
            }
        }
        a.pointer_x -= left;
        c.controls(a, width, bottom + extra);
        a.pointer_x += left;
        if floating {
            c.fill(0, bottom, width, 1, EDGE);
            c.fill(0, bottom, 1, BAR + extra, EDGE);
            c.fill(width - 1, bottom, 1, BAR + extra, EDGE);
        }
        for (r, _) in &mut a.hits[start..] {
            r.left += left;
            r.right += left
        }
        SetViewportOrgEx(mem, 0, 0, null_mut());
    }
    // Cut a temporary hole in VLC's child surface for the panel. The video
    // keeps its dimensions and clock while custom controls are shown.
    let popup = if preview {
        let x = (a.pointer_x - 83).clamp(3, (w - 169).max(3));
        let y = bottom - 114;
        let t = a.hover_second(w);
        if let Some(data) = a.thumbs.get(t) {
            c.fill(x, y, 166, 112, EDGE);
            c.fill(x + 1, y + 1, 164, 110, INK);
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
            bi.bmiHeader.biWidth = thumb::W;
            bi.bmiHeader.biHeight = -thumb::H;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            SetDIBitsToDevice(
                mem,
                x + 3,
                y + 3,
                160,
                90,
                0,
                0,
                0,
                90,
                data.as_ptr() as _,
                &bi,
                DIB_RGB_COLORS,
            );
            c.bitmap(x + 59, y + 98, &clock(t * 1000), 1, MINT);
        }
        Some([w, bottom - top, x, y - top, x + 166, y + 112 - top])
    } else if a.panel.open() {
        let r = if a.panel.page == Page::Plus(Tab::Collection) {
            c.collection(a, w, head, h)
        } else {
            c.panel(
                a,
                w,
                if overlay_menu { MENU_H } else { head },
                if editing { h } else { bottom },
            )
        };
        video.then_some([
            w,
            bottom - top,
            r.left,
            r.top - top,
            r.right,
            r.bottom - top,
        ])
    } else if let Some((text, pixel)) = cue {
        let width = (text.chars().count() as i32 * 7 + 24).min(w - 20);
        let x = (w - width) / 2;
        let y = (bottom - 42).max(top);
        c.fill(x, y, width, 24, INK);
        c.label(
            rect(x, y, width, 24),
            &text,
            14,
            if pixel { GOLD } else { TEXT },
            true,
        );
        Some([w, bottom - top, x, y - top, x + width, y + 24 - top])
    } else {
        Option::None
    };
    let bar = if floating && !hidden {
        Some([left, bottom, left + width, bottom + BAR + extra])
    } else {
        Option::None
    };
    let [first, second] = if study {
        c.study_text(a, w, top, bottom)
    } else {
        [[0; 4]; 2]
    };
    let clip = if popup.is_some() || bar.is_some() || first[3] > 0 || second[3] > 0 {
        let [_, _, x, y, r, b] = popup.unwrap_or_default();
        let [bx, by, br, bb] = bar.unwrap_or_default();
        Some([
            w,
            surface_bottom - top,
            x,
            y,
            r,
            b,
            bx,
            by,
            br,
            bb,
            first[0],
            first[1],
            first[2],
            first[3],
            second[0],
            second[1],
            second[2],
            second[3],
        ])
    } else {
        Option::None
    };
    if a.clip != clip {
        if let Some([cw, ch, x, y, right, b, bx, by, br, bb, u, v, m, n, j, k, g, f]) = clip {
            let region = CreateRectRgn(0, if overlay_menu { MENU_H } else { 0 }, cw, ch);
            for (l, t, r, d) in [
                (x, y, right, b),
                (bx, by, br, bb),
                (u, v, m, n),
                (j, k, g, f),
            ] {
                if r <= l || d <= t {
                    continue;
                }
                let hole = CreateRectRgn(l, t, r, d);
                CombineRgn(region, region, hole, RGN_DIFF);
                DeleteObject(hole);
            }
            if !region.is_null() && SetWindowRgn(a.screen, region, 1) != 0 {
                a.clip = clip;
            } else if !region.is_null() {
                DeleteObject(region);
            }
        } else if SetWindowRgn(a.screen, null_mut(), 1) != 0 {
            a.clip = Option::None;
        }
    }
    if a.smoke && !video && a.queue.is_empty() && matches!(a.tick, 5 | 10) {
        for (r, action) in &a.hits {
            assert_eq!(
                a.hit((r.left + r.right) / 2, (r.top + r.bottom) / 2),
                *action
            );
        }
    }
    // Acquire the paint DC only after the video child and overlay holes agree.
    ReleaseDC(a.win, dc);
    let dc = BeginPaint(a.win, &mut ps);
    if compact {
        if header > 0 {
            BitBlt(dc, 0, 0, w, header, mem, 0, 0, SRCCOPY);
        }
        if !hidden {
            BitBlt(
                dc,
                left,
                bottom,
                width,
                BAR + extra,
                mem,
                left,
                header,
                SRCCOPY,
            );
        }
    } else {
        BitBlt(dc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    }
    SelectObject(mem, old);
    if a.smoke
        && matches!(a.tick, 5..=13 | 15 | 16 | 18..=27 | 31..=33 | 48..=50)
        && !video
        && a.queue.is_empty()
    {
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            pixels.as_mut_ptr() as _,
            &mut bi,
            DIB_RGB_COLORS,
        );
        let prefix = match a.tick {
            31 => "news",
            32 => "updates",
            33 => "addons",
            48 => "collection",
            49 => "kittix-clips",
            50 => "quick-tools",
            18 => "welcome",
            19 => "setup",
            20 => "themes",
            21 => "arcade",
            22 => "ocean",
            23 => "fire",
            24 => "honey",
            25 => "fern",
            26 => "cherry",
            27 => "stars",
            15 | 16 => "editor",
            6 => "menu",
            7 => "settings",
            8 => "files",
            9 => "shelf",
            13 => "tools",
            11 => "help",
            12 => "hover",
            _ => "preview",
        };
        let _ = std::fs::write(format!("{prefix}-{w}x{h}.bgra"), pixels);
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(a.win, &ps);
}

thread_local! {pub(super) static FAILED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
static BOOT_PROGRESS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
thread_local! {static BOOT:RefCell<Option<std::thread::JoinHandle<anyhow::Result<()>>>>=const{RefCell::new(Option::None)};}
pub(super) unsafe fn failure(win: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let mut r = zeroed();
    GetClientRect(win, &mut r);
    let w = r.right;
    let running = BOOT.with_borrow(|job| job.is_some());
    let missing = !components::Kind::Playback.available();
    let status = BOOT_PROGRESS.load(std::sync::atomic::Ordering::Relaxed);
    let action = if running {
        format!("Installing   {}%", status)
    } else if missing {
        "Download VLC (83 MB)".into()
    } else {
        "Close".into()
    };
    match msg {
        WM_TIMER => {
            if BOOT.with_borrow(|job| job.as_ref().is_some_and(|j| j.is_finished())) {
                KillTimer(win, 42);
                let result = BOOT.with_borrow_mut(|job| job.take().unwrap().join());
                if matches!(result, Ok(Ok(())))
                    && std::env::current_exe()
                        .and_then(|path| {
                            std::process::Command::new(path)
                                .args(std::env::args_os().skip(1))
                                .spawn()
                        })
                        .is_ok()
                {
                    DestroyWindow(win);
                    return 0;
                }
                MessageBoxW(
                    win,
                    w!("Check your connection and disk space, or install 64-bit VLC 3 manually."),
                    w!("Playback setup failed"),
                    MB_OK | MB_ICONERROR,
                );
            }
            InvalidateRect(win, null_mut(), 0);
            0
        }
        WM_CLOSE if running => 0,

        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(win, &mut ps);
            let c = Canvas(dc);
            c.fill(0, 0, w, r.bottom, BG);
            c.fill(0, 0, w, HEAD, PANEL);
            c.label(
                rect(14, 0, w - 60, HEAD),
                "Kittix playback setup",
                14,
                GOLD,
                false,
            );
            c.icon(w - 20, 14, &[65, 34, 20, 8, 20, 34, 65], TEXT);
            c.label(
                rect(18, 51, w - 36, 24),
                "Kittix needs 64-bit VLC 3 to play media.",
                14,
                TEXT,
                false,
            );
            c.label(
                rect(18, 77, w - 36, 24),
                if missing {
                    "Get it from VideoLAN, or install VLC 3 yourself."
                } else {
                    "Check your VLC installation or KITTIX_VLC folder."
                },
                14,
                DIM,
                false,
            );
            if running {
                c.fill(18, 105, (w - 36) * status as i32 / 100, 3, MINT);
            }
            c.bevel(rect(w / 2 - 104, 119, 208, 28), false, false);
            c.label(rect(w / 2 - 104, 119, 208, 28), &action, 14, GOLD, true);
            EndPaint(win, &ps);
            0
        }
        WM_KEYDOWN | WM_LBUTTONUP => {
            let x = lp as i16 as i32;
            let y = (lp >> 16) as i16 as i32;
            if running {
                return 0;
            }
            if (msg == WM_KEYDOWN && wp == 27) || (msg == WM_LBUTTONUP && y < HEAD && x > w - 36) {
                PostMessageW(win, WM_CLOSE, 0, 0);
            } else if (msg == WM_KEYDOWN && wp == 13)
                || (msg == WM_LBUTTONUP && (119..147).contains(&y) && (x - w / 2).abs() < 104)
            {
                if missing {
                    BOOT.with_borrow_mut(|j| {
                        *j = Some(std::thread::spawn(|| {
                            components::install(components::Kind::Playback, &BOOT_PROGRESS)
                        }))
                    });
                    SetTimer(win, 42, 100, Option::None);
                } else {
                    PostMessageW(win, WM_CLOSE, 0, 0);
                }
            }
            0
        }
        _ => DefWindowProcW(win, msg, wp, lp),
    }
}
