//! Standalone Windows format picker, shared by Setup and the player.
//! Runs before media initialization and never modifies Windows UserChoice.
use crate::{
    associations::{register_selection, FORMAT_COUNT},
    formats::{AUDIO, VIDEO},
    wide,
};
use std::{
    cell::Cell,
    mem::zeroed,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::*,
            Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW},
            WindowsAndMessaging::*,
        },
    },
};
const VIDEO_ID: i32 = 10;
const AUDIO_ID: i32 = 11;
const FIRST: i32 = 100;
const OPEN: i32 = 20;
const STATUS: i32 = 21;
const HELP: i32 = 22;
const REFRESH: i32 = 23;
use crate::{
    associations::{menu_enabled, set_menu},
    pixel::*,
};
const BG: u32 = 0x19110f;
const SIDE: u32 = 0x392825;
const LINE: u32 = 0x725751;
const GOLD: u32 = 0x67bcff;
const MINT: u32 = 0xcef191;
const TEXT: u32 = 0xeae4e1;
const DIM: u32 = 0xc2afa9;
const MENU: i32 = 26;
const CLEAR: i32 = 24;
fn common(ext: &str) -> bool {
    matches!(
        ext,
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "mp3" | "wav" | "flac" | "aac"
    )
}

thread_local! {static ACTUAL:Cell<[bool;FORMAT_COUNT]>=const{Cell::new([false;FORMAT_COUNT])};}
#[link(name = "shlwapi")]
extern "system" {
    fn AssocQueryStringW(
        flags: u32,
        what: u32,
        assoc: *const u16,
        extra: *const u16,
        out: *mut u16,
        len: *mut u32,
    ) -> i32;
}
fn current(ext: &str, exe: &Path) -> bool {
    use std::os::windows::ffi::OsStringExt;
    let mut buf = [0u16; 32768];
    let mut size = buf.len() as u32;
    // ASSOCSTR_EXECUTABLE, resolved for this user's open verb.
    let result = unsafe {
        AssocQueryStringW(
            0,
            2,
            wide(&format!(".{ext}")).as_ptr(),
            w!("open"),
            buf.as_mut_ptr(),
            &mut size,
        )
    };
    result == 0
        && size > 1
        && Path::new(&std::ffi::OsString::from_wide(&buf[..size as usize - 1]))
            .as_os_str()
            .eq_ignore_ascii_case(exe.as_os_str())
}
fn formats() -> impl Iterator<Item = &'static str> {
    VIDEO.iter().chain(AUDIO).copied()
}
fn range(id: i32) -> std::ops::Range<usize> {
    if id == VIDEO_ID {
        0..VIDEO.len()
    } else {
        VIDEO.len()..FORMAT_COUNT
    }
}
unsafe fn selected(h: HWND) -> [bool; FORMAT_COUNT] {
    std::array::from_fn(|i| SendMessageW(GetDlgItem(h, FIRST + i as i32), BM_GETCHECK, 0, 0) == 1)
}
unsafe fn label(h: HWND, id: i32, s: &str) {
    SetWindowTextW(GetDlgItem(h, id), wide(s).as_ptr());
}
unsafe fn refresh(h: HWND, query: bool) {
    if query {
        if let Ok(exe) = std::env::current_exe() {
            let mut actual = [false; FORMAT_COUNT];
            for (i, ext) in formats().enumerate() {
                actual[i] = current(ext, &exe);
                let item = GetDlgItem(h, FIRST + i as i32);
                if actual[i] {
                    SendMessageW(item, BM_SETCHECK, 0, 0);
                }
                EnableWindow(item, (!actual[i]) as i32);
                label(
                    h,
                    FIRST + i as i32,
                    &format!(".{}{}", ext, if actual[i] { "   Default" } else { "" }),
                );
            }
            ACTUAL.set(actual);
            SendMessageW(
                GetDlgItem(h, MENU),
                BM_SETCHECK,
                menu_enabled(&exe) as usize,
                0,
            );
        }
    }
    let picks = selected(h);
    let actual = ACTUAL.get();
    for id in [VIDEO_ID, AUDIO_ID] {
        let available = range(id).filter(|&i| !actual[i]).count();
        let count = range(id).filter(|&i| picks[i]).count();
        let state = if count == 0 {
            0
        } else if count == available {
            1
        } else {
            2
        };
        SendMessageW(GetDlgItem(h, id), BM_SETCHECK, state, 0);
        EnableWindow(GetDlgItem(h, id), (available > 0) as i32);
        EnableWindow(
            GetDlgItem(h, id + 2),
            formats()
                .enumerate()
                .any(|(i, e)| range(id).contains(&i) && common(e) && !actual[i]) as i32,
        );
    }
    let pending = picks.iter().filter(|v| **v).count();
    let done = actual.iter().filter(|v| **v).count();
    for id in [OPEN, CLEAR] {
        EnableWindow(GetDlgItem(h, id), (pending > 0) as i32);
    }
    label(
        h,
        STATUS,
        &format!("{done} of {FORMAT_COUNT} already open with Kittix    /    {pending} to confirm"),
    );
    RedrawWindow(h, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
}
unsafe fn settings(h: HWND) -> std::io::Result<()> {
    refresh(h, true);
    if !selected(h).contains(&true) {
        return Ok(());
    }
    let exe = std::env::current_exe()?;
    register_selection(&exe, &selected(h))?;
    launch_settings(h)
}
unsafe fn launch_settings(h: HWND) -> std::io::Result<()> {
    for uri in [
        "ms-settings:defaultapps?registeredAppUser=Kittix",
        "ms-settings:defaultapps",
    ] {
        if ShellExecuteW(
            h,
            w!("open"),
            wide(uri).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        ) as isize
            > 32
        {
            if !h.is_null() {
                label(
                    h,
                    HELP,
                    "In Default apps, select Kittix for each chosen type. Return here to verify.",
                );
            }
            return Ok(());
        }
    }
    Err(std::io::Error::last_os_error())
}

unsafe fn draw_control(h: HWND, dc: HDC) {
    let id = GetDlgCtrlID(h);
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    let mut buf = [0u16; 160];
    let n = GetWindowTextW(h, buf.as_mut_ptr(), 160);
    let s = String::from_utf16_lossy(&buf[..n as usize]);
    let enabled = IsWindowEnabled(h) != 0;
    let focus = GetFocus() == h;
    let group = matches!(id, VIDEO_ID | AUDIO_ID);
    let panel = group || id >= FIRST || matches!(id, 12 | 13);
    let bg = if panel { SIDE } else { BG };
    block(dc, 0, 0, r.right, r.bottom, bg);
    if matches!(id, 1 | HELP | STATUS) {
        crate::pixel::label(
            dc,
            r,
            &s,
            if id == 1 { 22 } else { 16 },
            match id {
                1 => GOLD,
                STATUS => MINT,
                _ => DIM,
            },
            false,
        );
    } else if group || id >= FIRST || id == MENU {
        let state = SendMessageW(h, BM_GETCHECK, 0, 0) as usize;
        let active = id >= FIRST && !enabled;
        if focus {
            block(dc, 0, 0, r.right, r.bottom, LINE);
        }
        check(
            dc,
            5,
            (r.bottom - 16) / 2,
            if active { 1 } else { state },
            BG,
            if active || id == MENU { MINT } else { GOLD },
            if focus { TEXT } else { DIM },
        );
        r.left = 30;
        crate::pixel::label(
            dc,
            r,
            &s,
            16,
            if active {
                MINT
            } else if !enabled {
                DIM
            } else if group || state == 1 {
                GOLD
            } else {
                TEXT
            },
            false,
        );
    } else {
        let accent = if enabled && SendMessageW(h, BM_GETSTATE, 0, 0) & 4 != 0 {
            MINT
        } else if enabled && id == OPEN {
            GOLD
        } else if panel {
            BG
        } else {
            SIDE
        };
        button(
            dc,
            r,
            accent,
            if focus {
                MINT
            } else if accent == GOLD {
                TEXT
            } else {
                LINE
            },
        );
        crate::pixel::label(
            dc,
            r,
            &s,
            16,
            if !enabled {
                DIM
            } else if accent == MINT || accent == GOLD {
                BG
            } else {
                TEXT
            },
            true,
        );
    }
}
unsafe extern "system" fn skin(
    h: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    _: usize,
    _: usize,
) -> isize {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            draw_control(h, dc);
            EndPaint(h, &ps);
            0
        }
        WM_PRINTCLIENT => {
            draw_control(h, wp as HDC);
            0
        }
        WM_ERASEBKGND => 1,
        _ => {
            let result = DefSubclassProc(h, msg, wp, lp);
            if matches!(
                msg,
                WM_SETFOCUS | WM_KILLFOCUS | BM_SETSTATE | BM_SETCHECK | WM_ENABLE
            ) {
                InvalidateRect(h, null(), 0);
            }
            result
        }
    }
}
unsafe fn backdrop(dc: HDC) {
    block(dc, 0, 0, 720, 514, BG);
    DrawIconEx(
        dc,
        21,
        12,
        LoadIconW(GetModuleHandleW(null()), 1 as _),
        48,
        48,
        0,
        null_mut(),
        DI_NORMAL,
    );
    for (x, y, c) in [(638, 40, MINT), (658, 21, GOLD), (686, 44, GOLD)] {
        block(dc, x - 4, y, 10, 2, c);
        block(dc, x, y - 4, 2, 10, c);
    }
    for x in [18, 366] {
        block(dc, x, 74, 336, 293, LINE);
        block(dc, x + 2, 76, 332, 289, SIDE);
        block(dc, x + 12, 119, 312, 1, LINE);
    }
    block(dc, 18, 448, 684, 1, LINE);
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            backdrop(dc);
            EndPaint(h, &ps);
        }
        WM_PRINTCLIENT => backdrop(wp as HDC),
        WM_ACTIVATE if wp & 65535 != 0 && !GetDlgItem(h, OPEN).is_null() => refresh(h, true),
        WM_COMMAND => {
            let id = (wp & 65535) as i32;
            match id {
                2 => {
                    DestroyWindow(h);
                }

                VIDEO_ID | AUDIO_ID | 12 | 13 | CLEAR => {
                    let group = if matches!(id, 12 | 13) { id - 2 } else { id };
                    let on = id != CLEAR && SendMessageW(GetDlgItem(h, id), BM_GETCHECK, 0, 0) != 1;
                    for (i, ext) in formats().enumerate() {
                        if !ACTUAL.get()[i] && (id == CLEAR || range(group).contains(&i)) {
                            let pick = on && (!matches!(id, 12 | 13) || common(ext));
                            SendMessageW(
                                GetDlgItem(h, FIRST + i as i32),
                                BM_SETCHECK,
                                pick as usize,
                                0,
                            );
                        }
                    }
                    refresh(h, false);
                }
                MENU => {
                    let on = SendMessageW(GetDlgItem(h, MENU), BM_GETCHECK, 0, 0) == 1;
                    if let Err(e) = std::env::current_exe().and_then(|exe| set_menu(&exe, on)) {
                        MessageBoxW(
                            h,
                            wide(&format!("Could not change the Explorer menu: {e}")).as_ptr(),
                            w!("Kittix"),
                            MB_ICONERROR,
                        );
                    }
                    refresh(h, true);
                }
                OPEN => {
                    if let Err(e) = settings(h) {
                        MessageBoxW(h,wide(&format!("Could not open Default apps: {e}\nGo to Settings > Apps > Default apps > Kittix.")).as_ptr(),w!("Kittix"),MB_ICONERROR);
                    }
                }
                REFRESH => refresh(h, true),
                _ if (FIRST..FIRST + FORMAT_COUNT as i32).contains(&id) => refresh(h, false),
                _ => {}
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
pub fn run() {
    unsafe {
        let instance = GetModuleHandleW(null());
        let bg = CreateSolidBrush(BG);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: w!("KittixFormats"),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1 as _),
            hbrBackground: bg,
            ..zeroed()
        };
        RegisterClassW(&class);
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 720,
            bottom: 514,
        };
        AdjustWindowRect(&mut r, style, 0);
        let (width, height) = (r.right - r.left, r.bottom - r.top);
        let h = CreateWindowExW(
            0,
            class.lpszClassName,
            w!("Kittix - Default formats"),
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
        if h.is_null() {
            MessageBoxW(
                null_mut(),
                w!("Cannot open the format picker."),
                w!("Kittix"),
                MB_ICONERROR,
            );
            return;
        }
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            h,
            20,
            (&1i32 as *const i32).cast(),
            4,
        );
        let item = |id: i32, name: &str, x, y, width, height, kind: i32| {
            let child = CreateWindowExW(
                0,
                if kind < 0 { w!("STATIC") } else { w!("BUTTON") },
                wide(name).as_ptr(),
                WS_CHILD
                    | WS_VISIBLE
                    | if kind < 0 {
                        0
                    } else {
                        WS_TABSTOP | kind as u32
                    },
                x,
                y,
                width,
                height,
                h,
                id as _,
                instance,
                null(),
            );

            SetWindowSubclass(child, Some(skin), 1, 0);
        };
        item(1, "Default player", 84, 10, 510, 28, -1);
        item(STATUS, "", 84, 39, 510, 22, -1);
        for (id, title, preset, x) in [
            (VIDEO_ID, "All video", "Common video", 30),
            (AUDIO_ID, "All audio", "Common audio", 378),
        ] {
            item(id, title, x, 82, 154, 30, BS_3STATE);
            item(id + 2, preset, x + 164, 82, 148, 30, BS_PUSHBUTTON);
            for (n, i) in range(id).enumerate() {
                item(
                    FIRST + i as i32,
                    "",
                    x + (n % 2) as i32 * 158,
                    126 + (n / 2) as i32 * 29,
                    154,
                    27,
                    BS_AUTOCHECKBOX,
                );
            }
        }
        item(
            MENU,
            "Play with Kittix in the File Explorer menu",
            18,
            376,
            490,
            32,
            BS_AUTOCHECKBOX,
        );
        item(CLEAR, "Clear selection", 540, 376, 162, 32, BS_PUSHBUTTON);
        item(
            HELP,
            "Pick formats above, then confirm each one in Windows. Other formats stay unchanged.",
            22,
            411,
            680,
            28,
            -1,
        );
        item(REFRESH, "Check defaults", 18, 462, 162, 36, BS_PUSHBUTTON);
        item(2, "Close", 322, 462, 118, 36, BS_PUSHBUTTON);
        item(
            OPEN,
            "Open Windows Default apps",
            454,
            462,
            248,
            36,
            BS_PUSHBUTTON,
        );
        refresh(h, true);
        ShowWindow(h, SW_SHOW);
        SetFocus(GetDlgItem(h, VIDEO_ID));
        let mut m = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if m.message == WM_KEYDOWN && m.wParam == 13 {
                SendMessageW(GetFocus(), BM_CLICK, 0, 0);
                continue;
            }
            if IsDialogMessageW(h, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
#[test]
fn selection_groups() {
    assert_eq!(formats().filter(|e| common(e)).count(), 9);
    assert_eq!(formats().count(), FORMAT_COUNT);
    assert_eq!(range(VIDEO_ID).len(), VIDEO.len());
    assert_eq!(range(AUDIO_ID).len(), AUDIO.len());
    assert_eq!(range(VIDEO_ID).end, range(AUDIO_ID).start);
    assert!(register_selection(Path::new("unused"), &[false; FORMAT_COUNT]).is_err());
}

#[test]
fn manual_settings_link() {
    if std::env::var_os("KITTIX_TEST_SETTINGS_LINK").is_some() {
        unsafe { launch_settings(null_mut()).unwrap() }
    }
}
