use crate::{logo, setup};
use anyhow::{ensure, Context, Result};
use std::{
    cell::RefCell,
    mem::zeroed,
    ptr::{null, null_mut},
    thread,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

use crate::components::Kind::{Media, Playback};
use std::sync::atomic::{AtomicUsize, Ordering};
static PROGRESS: AtomicUsize = AtomicUsize::new(0);
static CURRENT: AtomicUsize = AtomicUsize::new(0);
pub fn dependencies(tools: bool) -> Result<()> {
    for (i, (part, selected)) in [(Playback, true), (Media, tools)].into_iter().enumerate() {
        if selected && !part.available() {
            CURRENT.store(i + 1, Ordering::Relaxed);
            crate::components::install(part, &PROGRESS)
                .with_context(|| format!("Could not install {}.", part.spec().id))?;
        }
    }
    CURRENT.store(0, Ordering::Relaxed);
    Ok(())
}
const BG: u32 = 0x201713;
const SIDE: u32 = 0x30231e;
const LINE: u32 = 0x493934;
const TEXT: u32 = 0xfff8f6;
const DIM: u32 = 0xcbb8b0;
const GOLD: u32 = 0x68baff;
const MINT: u32 = 0xcef191;
const NEXT: i32 = 1;
const CANCEL: i32 = 2;
const BACK: i32 = 3;
const DESK: i32 = 4;
const ASSOC: i32 = 5;
const TOOLS: i32 = 6;
const DEFAULTS: i32 = 7;
const DONE: u32 = WM_APP + 1;
struct State {
    page: usize,
    options: [bool; 3],
    job: Option<thread::JoinHandle<Result<()>>>,
    error: String,
    step: i32,
}
thread_local! {static UI:RefCell<State>=const { RefCell::new(State{page:0,options:[true;3],job:None,error:String::new(),step:0}) };}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
unsafe fn fill(dc: HDC, r: RECT, c: u32) {
    let b = CreateSolidBrush(c);
    FillRect(dc, &r, b);
    DeleteObject(b);
}
#[allow(clippy::too_many_arguments)]
unsafe fn label(dc: HDC, mut r: RECT, s: &str, size: i32, bold: bool, c: u32, center: bool) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        if bold { 650 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w!("Segoe UI"),
    );
    let old = SelectObject(dc, font);
    SetTextColor(dc, c);
    SetBkMode(dc, TRANSPARENT as i32);
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut r,
        DT_NOPREFIX
            | if center {
                DT_CENTER | DT_SINGLELINE | DT_VCENTER
            } else {
                DT_WORDBREAK | DT_LEFT
            },
    );
    SelectObject(dc, old);
    DeleteObject(font);
}
unsafe fn paint(hwnd: HWND, s: &State) {
    let mut ps = zeroed();
    let d = BeginPaint(hwnd, &mut ps);
    let dc = CreateCompatibleDC(d);
    let bmp = CreateCompatibleBitmap(d, 720, 444);
    let old = SelectObject(dc, bmp);
    fill(dc, rect(0, 0, 720, 444), BG);
    if s.page == 0 {
        // The indexed Windows bitmap has a 14-byte file header, a 40-byte
        // DIB header and 256 RGBQUADs. Align the palette for GDI.
        let poster = include_bytes!("../welcome.bmp");
        let mut info = [0u32; 266];
        std::ptr::copy_nonoverlapping(poster.as_ptr().add(14), info.as_mut_ptr().cast(), 1064);
        StretchDIBits(
            dc,
            0,
            0,
            720,
            374,
            0,
            0,
            720,
            374,
            poster.as_ptr().add(1078).cast(),
            info.as_ptr().cast(),
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        fill(dc, rect(0, 374, 720, 1), LINE);
        label(
            dc,
            rect(132, 384, 425, 40),
            "Choose components on the next screen",
            15,
            false,
            DIM,
            true,
        );
    } else {
        fill(dc, rect(0, 0, 190, 444), SIDE);
        for (i, row) in logo::PIXELS.iter().enumerate() {
            for (j, ch) in row.bytes().enumerate() {
                let color = match ch {
                    b'#' => 0x1b1010,
                    b'g' => GOLD,
                    b'o' => 0x4673d2,
                    b'w' => 0xade7ff,
                    b'm' => MINT,
                    b'p' => 0x879bff,
                    b't' => 0x383518,
                    _ => continue,
                };
                fill(dc, rect(39 + j as i32 * 7, 38 + i as i32 * 7, 7, 7), color)
            }
        }
        for (x, y) in [(29, 60), (154, 118), (142, 37)] {
            fill(dc, rect(x - 4, y, 9, 1), GOLD);
            fill(dc, rect(x, y - 4, 1, 9), GOLD)
        }
        label(dc, rect(0, 148, 190, 42), "Kittix", 30, true, TEXT, true);
        label(
            dc,
            rect(0, 190, 190, 24),
            concat!("WINDOWS   /   ", env!("CARGO_PKG_VERSION")),
            12,
            true,
            DIM,
            true,
        );
        for (i, item) in ["Welcome", "Components", "Install", "Finish"]
            .iter()
            .enumerate()
        {
            let y = 239 + 35 * i as i32;
            let active = match s.page {
                3 => 2,
                4 => 3,
                p => p,
            };
            let c = if i == active {
                GOLD
            } else if i < active {
                MINT
            } else {
                DIM
            };
            fill(dc, rect(39, y + 8, 8, 8), c);
            label(dc, rect(61, y, 120, 26), item, 16, i == active, c, false);
        }
        let title = [
            "Welcome to Kittix",
            "Select components",
            "Ready to install",
            "Installing Kittix",
            "You’re all set",
        ][s.page];
        label(dc, rect(226, 40, 474, 50), title, 30, true, TEXT, false);
        let text = |y: i32, st: &str| label(dc, rect(228, y, 452, 88), st, 16, false, DIM, false);
        match s.page {
            1 => {
                text(
                    89,
                    if Playback.available() {
                        "Playback ready   ·   VLC detected"
                    } else {
                        "Required   ·   VLC 3 playback from VideoLAN (83 MB)"
                    },
                );
                if Media.available() {
                    text(220, "Media Tools already available");
                }
                text(264, "All 11 themes and icon sets are included.");
                text(
                    312,
                    "Registration adds Kittix to Open with. Choose defaults in Windows after installation.",
                );
            }
            2 => {
                label(
                    dc,
                    rect(228, 99, 445, 22),
                    "Install location",
                    15,
                    true,
                    MINT,
                    false,
                );
                label(
                    dc,
                    rect(228, 125, 452, 56),
                    &setup::root().unwrap_or_default().display().to_string(),
                    15,
                    false,
                    TEXT,
                    false,
                );
                let mut list = vec![];
                if !Playback.available() {
                    list.push("VLC 3   ·   83 MB from VideoLAN");
                }
                if s.options[2] && !Media.available() {
                    list.push("Media Tools   ·   115 MB from Gyan");
                }
                if list.is_empty() {
                    text(192, "No additional downloads required.");
                } else {
                    text(178, &list.join("\n"));
                    text(276,"These downloads are verified before installation. Components are stored in your local Kittix folder.");
                }
                if !s.error.is_empty() {
                    fill(dc, rect(216, 178, 491, 180), BG);
                    label(
                        dc,
                        rect(228, 184, 448, 170),
                        &s.error,
                        15,
                        false,
                        GOLD,
                        false,
                    );
                }
            }
            3 => {
                let n = CURRENT.load(Ordering::Relaxed);
                let pct = PROGRESS.load(Ordering::Relaxed);
                let item = [
                    "Installing application files",
                    "VLC playback",
                    "Media Tools",
                ][n];
                text(
                    110,
                    &if n == 0 {
                        item.to_string()
                    } else {
                        format!("{item}    {pct}%")
                    },
                );
                fill(dc, rect(228, 219, 445, 6), LINE);
                if n == 0 {
                    fill(dc, rect(228 + s.step, 219, 75, 6), MINT);
                } else {
                    fill(dc, rect(228, 219, 445 * pct as i32 / 100, 6), MINT);
                }
                text(
                    255,
                    "Please keep this window open while Setup verifies and installs your files.",
                );
            }
            _ => {
                text(110, "Kittix is installed. Open it from your Start menu.");
                text(168, "Open Windows Default apps to choose Kittix for your audio and video files. Confirm each file type Windows asks about.");
                text(
                    298,
                    if s.options[1] {
                        "You can also do this later from Help → Welcome."
                    } else {
                        "Using this button registers Kittix for Open with."
                    },
                );
            }
        }
        fill(dc, rect(190, 365, 530, 1), LINE);
    }
    BitBlt(d, 0, 0, 720, 444, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
}
unsafe fn update(h: HWND) {
    let page = UI.with_borrow(|s| s.page);
    for id in 1..=DEFAULTS {
        let btn = GetDlgItem(h, id);
        let show = match id {
            NEXT => page != 3,
            BACK => page == 1 || page == 2,
            CANCEL => page < 3,
            DEFAULTS => page == 4,
            TOOLS => page == 1 && !Media.available(),
            _ => page == 1,
        };
        if id == NEXT {
            SetWindowTextW(
                btn,
                wide(["Next", "Next", "Install", "Installing", "Finish"][page]).as_ptr(),
            );
        }
        ShowWindow(btn, if show { SW_SHOW } else { SW_HIDE });
    }
    if page != 3 {
        SetFocus(GetDlgItem(h, NEXT));
    }
    InvalidateRect(h, null(), 0);
}
unsafe fn draw(b: &DRAWITEMSTRUCT) {
    let id = b.CtlID as i32;
    let mut buf = [0u16; 96];
    let n = GetWindowTextW(b.hwndItem, buf.as_mut_ptr(), 96);
    let st = String::from_utf16_lossy(&buf[..n as usize]);
    let dc = b.hDC;
    let r = b.rcItem;
    let pressed = b.itemState & ODS_SELECTED != 0;
    if (DESK..=TOOLS).contains(&id) {
        fill(dc, r, BG);
        let check = UI.with_borrow(|s| s.options[(id - DESK) as usize]);
        fill(dc, rect(3, 11, 18, 18), if check { MINT } else { DIM });
        if check {
            label(dc, rect(3, 9, 18, 20), "✓", 16, true, BG, true);
        } else {
            fill(dc, rect(5, 13, 14, 14), BG);
        }
        label(dc, rect(33, 8, 409, 27), &st, 16, false, TEXT, false);
    } else {
        fill(
            dc,
            r,
            if pressed {
                MINT
            } else if id == NEXT {
                GOLD
            } else {
                LINE
            },
        );
        label(
            dc,
            r,
            &st,
            16,
            true,
            if pressed || id == NEXT { BG } else { TEXT },
            true,
        );
    }
    if b.itemState & ODS_FOCUS != 0 {
        let mut f = r;
        InflateRect(&mut f, -3, -3);
        DrawFocusRect(dc, &f);
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_PAINT => UI.with_borrow(|s| paint(h, s)),
        WM_ERASEBKGND => return 1,
        WM_DRAWITEM => {
            draw(&*(lp as *const DRAWITEMSTRUCT));
            return 1;
        }
        WM_COMMAND => {
            let id = (wp & 65535) as i32;
            let page = UI.with_borrow(|s| s.page);
            if page == 3 {
                return 0;
            }
            if id == DEFAULTS {
                if page == 4 {
                    let result = setup::root().and_then(|dir| {
                        let exe = dir.join("Kittix.exe");
                        ensure!(exe.is_file(), "Installed player not found");
                        crate::associations::choose(&exe)?;
                        Ok(())
                    });
                    if let Err(e) = result {
                        setup::dialog(
                            &format!(
                                "Could not open Default apps. {e}\nTry Help → Welcome in Kittix."
                            ),
                            false,
                        );
                    }
                }
                return 0;
            }
            if id == CANCEL || id == NEXT && page == 4 {
                DestroyWindow(h);
                return 0;
            }
            if (DESK..=TOOLS).contains(&id) && page == 1 {
                UI.with_borrow_mut(|s| s.options[(id - DESK) as usize] ^= true);
                InvalidateRect(GetDlgItem(h, id), null(), 0);
                return 0;
            }
            UI.with_borrow_mut(|s| {
                if id == BACK && page > 0 {
                    s.page -= 1;
                    s.error.clear();
                }
                if id == NEXT {
                    s.page += 1;
                    if page == 2 {
                        let [desk, assoc, tools] = s.options;
                        let win = h as usize;
                        s.job = Some(thread::spawn(move || {
                            let result = setup::install(desk, assoc, tools);
                            PostMessageW(win as HWND, DONE, 0, 0);
                            result
                        }));
                        SetTimer(h, 1, 45, None);
                    }
                }
            });
            update(h);
        }
        WM_TIMER => {
            UI.with_borrow_mut(|s| s.step = (s.step + 7) % 370);
            InvalidateRect(h, &rect(220, 100, 490, 140), 0);
        }
        DONE => {
            KillTimer(h, 1);
            UI.with_borrow_mut(|s| {
                if let Some(job) = s.job.take() {
                    match job
                        .join()
                        .unwrap_or_else(|_| Err(anyhow::anyhow!("Setup interrupted")))
                    {
                        Ok(()) => s.page = 4,
                        Err(e) => {
                            s.page = 2;
                            s.error = format!("{e:#}")
                        }
                    }
                }
            });
            update(h);
        }
        WM_CLOSE => {
            if UI.with_borrow(|s| s.page != 3) {
                DestroyWindow(h);
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
pub fn run() -> Result<()> {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: w!("KittixWizard"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1 as _),
            ..zeroed()
        };
        ensure!(
            RegisterClassW(&class) != 0,
            "Could not register Setup window"
        );
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut r = rect(0, 0, 720, 444);
        AdjustWindowRect(&mut r, style, 0);
        let (width, height) = (r.right - r.left, r.bottom - r.top);
        let h = CreateWindowExW(
            0,
            class.lpszClassName,
            w!("Kittix Setup"),
            style,
            (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
            (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
            width,
            height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        ensure!(!h.is_null(), "Could not open Setup");
        let dark = 1i32;
        DwmSetWindowAttribute(h, 20, (&dark as *const i32).cast(), 4);
        let default_label = crate::associations::default_label();
        for (id, caption, x, y, width) in [
            (DESK, "Create a desktop shortcut", 225, 126, 456),
            (
                ASSOC,
                "Register Kittix for audio and video files",
                225,
                169,
                456,
            ),
            (
                TOOLS,
                "Media Tools   ·   Edit, record and export   (115 MB)",
                225,
                212,
                456,
            ),
            (DEFAULTS, default_label.as_str(), 228, 240, 450),
            (CANCEL, "Cancel", 24, 384, 98),
            (BACK, "Back", 460, 384, 99),
            (NEXT, "Next", 571, 384, 112),
        ] {
            let btn = CreateWindowExW(
                0,
                w!("BUTTON"),
                wide(caption).as_ptr(),
                WS_CHILD | WS_TABSTOP | BS_OWNERDRAW as u32,
                x,
                y,
                width,
                40,
                h,
                id as _,
                instance,
                null(),
            );
            ensure!(!btn.is_null(), "Could not create Setup controls");
        }
        ShowWindow(h, SW_SHOW);
        update(h);
        let mut m = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if m.message == WM_KEYDOWN && m.wParam == 13 {
                let id = GetDlgCtrlID(GetFocus());
                SendMessageW(
                    h,
                    WM_COMMAND,
                    if (1..=3).contains(&id) || id == DEFAULTS {
                        id as usize
                    } else {
                        1
                    },
                    0,
                );
                continue;
            }
            if IsDialogMessageW(h, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        Ok(())
    }
}
