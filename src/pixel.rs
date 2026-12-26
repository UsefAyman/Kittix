use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};
pub unsafe fn block(dc: HDC, x: i32, y: i32, w: i32, h: i32, c: u32) {
    SetDCBrushColor(dc, c);
    FillRect(
        dc,
        &RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        },
        GetStockObject(DC_BRUSH),
    );
}
pub unsafe fn label(dc: HDC, r: RECT, s: &str, size: i32, c: u32, center: bool) -> bool {
    let scale = if size >= 24 {
        3
    } else if size >= 19 {
        2
    } else {
        1
    };
    let step = if scale == 1 { 7 } else { 6 * scale };
    let width = s.len() as i32 * step;
    if width > r.right - r.left
        || r.bottom - r.top > 56
        || s.chars()
            .any(|ch| ch != ' ' && crate::glyph::glyph(ch) == [0; 7])
    {
        return false;
    }
    let mut x = r.left
        + if center {
            (r.right - r.left - width) / 2
        } else {
            0
        };
    let pos = |i: i32| if scale == 1 { i * 3 / 2 } else { i * scale };
    let y = (r.top + r.bottom - pos(7)) / 2;
    for ch in s.chars() {
        for (i, row) in crate::glyph::glyph(ch).into_iter().enumerate() {
            let i = i as i32;
            for col in 0..5 {
                if row & (16 >> col) != 0 {
                    block(
                        dc,
                        x + col * scale,
                        y + pos(i),
                        scale,
                        pos(i + 1) - pos(i),
                        c,
                    );
                }
            }
        }
        x += step;
    }
    true
}
pub unsafe fn check(dc: HDC, x: i32, y: i32, state: usize, bg: u32, mint: u32, line: u32) {
    block(dc, x, y, 16, 16, if state == 0 { line } else { mint });
    match state {
        0 => block(dc, x + 2, y + 2, 12, 12, bg),
        1 => {
            for i in 0..4 {
                block(dc, x + 2 + i, y + 7 + i, 2, 2, bg)
            }
            for i in 0..7 {
                block(dc, x + 6 + i, y + 10 - i, 2, 2, bg)
            }
        }
        _ => block(dc, x + 3, y + 7, 10, 2, bg),
    }
}
pub unsafe fn button(dc: HDC, r: RECT, accent: u32, edge: u32) {
    let (x, y, w, h) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
    block(dc, x + 2, y, w - 4, h, edge);
    block(dc, x, y + 2, w, h - 4, edge);
    block(dc, x + 2, y + 2, w - 4, h - 4, accent);
}
