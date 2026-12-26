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
        UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};
const VIDEO_ID: i32 = 10;
const AUDIO_ID: i32 = 11;
const FIRST: i32 = 100;
const OPEN: i32 = 20;
const STATUS: i32 = 21;
const HELP: i32 = 22;
const REFRESH: i32 = 23;
const BG: u32 = 0x201713;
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
    let picks = selected(h);
    if query {
        if let Ok(exe) = std::env::current_exe() {
            let mut actual = [false; FORMAT_COUNT];
            for (i, ext) in formats().enumerate() {
                actual[i] = current(ext, &exe);
                label(
                    h,
                    FIRST + i as i32,
                    &format!(".{}{}", ext, if actual[i] { "  (Kittix)" } else { "" }),
                );
            }
            ACTUAL.set(actual);
        }
    }
    for id in [VIDEO_ID, AUDIO_ID] {
        let group = &picks[range(id)];
        let state = if group.iter().all(|&v| v) {
            1
        } else if group.contains(&true) {
            2
        } else {
            0
        };
        SendMessageW(GetDlgItem(h, id), BM_SETCHECK, state, 0);
    }
    let total = picks.iter().filter(|v| **v).count();
    let actual = ACTUAL.get();
    let done = (0..FORMAT_COUNT).filter(|&i| picks[i] && actual[i]).count();
    EnableWindow(GetDlgItem(h, OPEN), (total > 0) as i32);
    label(
        h,
        STATUS,
        &if total == 0 {
            "Select formats below. (Kittix) marks a current Windows default.".into()
        } else {
            format!(
                "{total} selected    /    {done} already open with Kittix    /    {} remaining",
                total - done
            )
        },
    );
}
unsafe fn settings(h: HWND) -> std::io::Result<()> {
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
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let dc = wp as HDC;
            let id = GetDlgCtrlID(lp as HWND);
            SetTextColor(
                dc,
                match id {
                    VIDEO_ID | AUDIO_ID | STATUS => 0xcef191,
                    1 => 0x68baff,
                    _ => 0xfff8f6,
                },
            );
            SetBkColor(dc, BG);
            SetDCBrushColor(dc, BG);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_ACTIVATE if wp & 65535 != 0 && !GetDlgItem(h, OPEN).is_null() => refresh(h, true),
        WM_COMMAND => {
            let id = (wp & 65535) as i32;
            match id {
                2 => {
                    DestroyWindow(h);
                }
                VIDEO_ID | AUDIO_ID => {
                    let check = SendMessageW(GetDlgItem(h, id), BM_GETCHECK, 0, 0) != 1;
                    for i in range(id) {
                        SendMessageW(
                            GetDlgItem(h, FIRST + i as i32),
                            BM_SETCHECK,
                            check as usize,
                            0,
                        );
                    }
                    refresh(h, false);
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
            right: 668,
            bottom: 504,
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
        let font = |size: i32, weight| {
            CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            )
        };
        let body = font(16, 400);
        let heading = font(21, 650);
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
            SendMessageW(
                child,
                WM_SETFONT,
                if id == 1 { heading } else { body } as usize,
                0,
            );
        };
        item(
            1,
            "Choose where Kittix plays by default",
            22,
            12,
            620,
            30,
            -1,
        );
        item(STATUS, "", 22, 46, 620, 24, -1);
        for (id, title, y) in [
            (VIDEO_ID, "All video formats", 76),
            (AUDIO_ID, "All audio formats", 236),
        ] {
            item(id, title, 22, y, 280, 26, BS_3STATE);
            for (n, i) in range(id).enumerate() {
                item(
                    FIRST + i as i32,
                    "",
                    28 + (n % 4) as i32 * 155,
                    y + 32 + (n / 4) as i32 * 30,
                    150,
                    26,
                    BS_AUTOCHECKBOX,
                );
            }
        }
        item(
            HELP,
            "Confirm in Windows. Unchecked formats keep their current player.",
            22,
            404,
            635,
            36,
            -1,
        );
        item(REFRESH, "Check defaults", 22, 450, 156, 36, BS_PUSHBUTTON);
        item(2, "Close", 302, 450, 108, 36, BS_PUSHBUTTON);
        item(
            OPEN,
            "Open Windows Default apps",
            420,
            450,
            226,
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
        DeleteObject(body);
        DeleteObject(heading);
    }
}
#[test]
fn selection_groups() {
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
