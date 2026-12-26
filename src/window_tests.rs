//! Exercise the real Win32 message path without stealing focus or opening personal media.
use super::*;
#[test]
#[ignore = "requires a local VLC 3 runtime"]
fn native_controls() {
    main()
}
fn inspect<T>(read: impl FnOnce(&App) -> T) -> T {
    APP.with(|s| read(s.borrow().as_ref().unwrap()))
}
unsafe fn point(win: HWND, act: Act) -> isize {
    SendMessageW(win, WM_PAINT, 0, 0);
    let pt = inspect(|a| {
        let (r, _) = a
            .hits
            .iter()
            .find(|(_, b)| *b == act)
            .unwrap_or_else(|| panic!("missing {act:?}"));
        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        assert_eq!(a.hit(x, y), act);
        (y << 16 | x) as isize
    });
    SendMessageW(win, WM_MOUSEMOVE, 0, pt);
    pt
}
unsafe fn click(win: HWND, act: Act) {
    let pt = point(win, act);
    SendMessageW(win, WM_LBUTTONDOWN, 1, pt);
    SendMessageW(win, WM_LBUTTONUP, 0, pt);
}
pub(super) unsafe fn exercise(win: HWND) {
    let mut msg = zeroed();
    for (action, cmd) in [(Min, SC_MINIMIZE), (Max, SC_MAXIMIZE)] {
        click(win, action);
        // Inspect the system command without bringing a window to the foreground.
        assert_ne!(
            PeekMessageW(&mut msg, win, WM_SYSCOMMAND, WM_SYSCOMMAND, PM_REMOVE),
            0
        );
        assert_eq!(msg.wParam, cmd as usize)
    }
    for (width, height) in [(492, 300), (1280, 720), (960, 620)] {
        SetWindowPos(
            win,
            null_mut(),
            0,
            0,
            width,
            height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        SendMessageW(win, WM_PAINT, 0, 0);
        let mut r = zeroed();
        GetClientRect(inspect(|a| a.screen), &mut r);
        assert_eq!(r.right, width);
        assert!(r.bottom > 0 && r.bottom < height);
    }
    APP.with(|cell| {
        cell.borrow_mut()
            .as_mut()
            .unwrap()
            .page(Page::Welcome(false))
    });
    click(win, Row(1));
    SendMessageW(win, WM_KILLFOCUS, 0, 0);
    assert!(inspect(
        |a| a.panel.page == Page::Welcome(false) && a.panel.foot.contains("file type")
    ));
    click(win, Row(0));
    click(win, Row(0));
    click(win, Row(2));
    click(win, Row(1));
    assert!(inspect(
        |a| a.settings.library.theme == 2 && a.settings.library.center
    ));
    click(win, Row(1));
    click(win, Row(5));
    assert!(inspect(|a| a.settings.library.welcomed && !a.panel.open()));
    SendMessageW(win, WM_SYSKEYDOWN, 77, 1 << 29);
    assert!(inspect(|a| a.panel.page == Page::Classic(0)));
    SendMessageW(win, WM_KEYDOWN, 37, 0);
    assert!(inspect(|a| a.panel.page == Page::Classic(6)));
    SendMessageW(win, WM_KEYDOWN, 39, 0);
    assert!(inspect(|a| a.panel.page == Page::Classic(0)));
    click(win, Dismiss);
    point(win, Classic(0));
    assert!(inspect(|a| !a.panel.open()));
    click(win, Classic(0));
    point(win, Classic(1));
    assert!(inspect(|a| a.panel.page == Page::Classic(1)));
    point(win, Row(4));
    assert!(inspect(|a| a.panel.pending.is_some()));
    point(win, Row(1));
    assert!(inspect(|a| a.panel.pending.is_none()));
    point(win, Row(4));
    std::thread::sleep(std::time::Duration::from_millis(330));
    SendMessageW(win, WM_TIMER, 1, 0);
    assert!(inspect(|a| a.panel.page == Page::Speed));
    point(win, Classic(0));
    point(win, Row(5)); // Quit must never trigger from hover
    assert!(inspect(
        |a| a.panel.page == Page::Classic(0) && a.panel.pending.is_none()
    ));
    click(win, Dismiss);
    for id in 0..7 {
        click(win, Classic(id));
        assert!(inspect(
            |a| a.panel.page == Page::Classic(id) && !a.panel.rows.is_empty()
        ));
    }
    click(win, Dismiss);
    click(win, Classic(6));
    click(win, Row(5));
    assert!(inspect(|a| a.panel.page == Page::News));
    click(win, Dismiss);
    click(win, Classic(6));
    click(win, Row(4));
    assert!(inspect(|a| a.panel.page == Page::Updates));
    click(win, Row(2));
    assert!(inspect(|a| a.settings.no_updates));
    click(win, Row(3));
    assert!(inspect(
        |a| a.settings.auto_download && !a.settings.no_updates
    ));
    click(win, Dismiss);
    click(win, Classic(2));
    click(win, Row(4));
    assert!(inspect(|a| a.panel.page == Page::Devices));
    click(win, Dismiss);
    click(win, BarMenu);
    assert!(inspect(|a| a.panel.page == Page::Menu));
    click(win, Row(0));
    assert!(inspect(|a| a.panel.page == Page::Browse(Open)));
    click(win, Find);
    for c in "Videos".chars() {
        SendMessageW(win, WM_CHAR, c as usize, 0);
    }
    assert!(inspect(|a| a.panel.search.as_deref() == Some("Videos")));
    SendMessageW(win, WM_KEYDOWN, 27, 0);
    click(win, Dismiss);
    assert!(!inspect(|a| a.panel.open()));
    APP.with(|s| {
        let mut app = s.borrow_mut();
        let a = app.as_mut().unwrap();
        a.queue = vec![
            "Episode 01.mkv".into(),
            "Episode 02.mkv".into(),
            "Episode 12.mkv".into(),
        ];
    });
    click(win, List);
    click(win, Find);
    for c in "2".chars() {
        SendMessageW(win, WM_CHAR, c as usize, 0);
    }
    assert_eq!(inspect(|a| a.panel.pos), 2);
    SendMessageW(win, WM_KEYDOWN, 114, 0);
    assert_eq!(inspect(|a| a.panel.pos), 3);
    SendMessageW(win, WM_KEYDOWN, 114, 0);
    assert_eq!(inspect(|a| a.panel.pos), 2);
    SendMessageW(win, WM_KEYDOWN, 27, 0);
    SendMessageW(win, WM_KEYDOWN, 46, 0);
    assert_eq!(inspect(|a| a.queue.len()), 2);
    APP.with(|s| {
        let mut cell = s.borrow_mut();
        let a = cell.as_mut().unwrap();
        a.panel_key(83, true);
        assert_eq!(a.queue, a.settings.library.mix);
        a.panel_key(82, true);
        assert_eq!(a.queue.len(), 2);
        a.settings.library.visit("Episode 02.mkv".into());
        a.settings.library.visit("Episode 12.mkv".into());
        a.act(Recent);
        a.panel_key(70, true);
        a.panel.find_char(48);
        assert_eq!(a.panel.pos, 1);
        a.panel_key(27, false);
        a.panel_key(32, false);
        assert_eq!(a.panel.pos, 0);
        assert_eq!(a.settings.library.pins.len(), 1);
        a.panel_key(46, false);
        assert!(a.settings.library.pins.is_empty());
        a.settings.forget();
        assert!(a.settings.library.mix.is_empty());
    });
    click(win, Dismiss);
    if std::env::var_os("KITTIX_TEST_ADDONS").is_some() {
        test_addons(win);
    }
    if let Some(clip) = std::env::var_os("KITTIX_TEST_CLIP") {
        playback(win, clip.into());
    }
    if let Some(dir) = std::env::var_os("KITTIX_TEST_FORMATS") {
        test_formats(win, PathBuf::from(dir));
    }
    click(win, Close);
    assert_ne!(
        PeekMessageW(&mut msg, win, WM_CLOSE, WM_CLOSE, PM_REMOVE),
        0
    );
    DispatchMessageW(&msg);
    assert_eq!(IsWindow(win), 0);
}

unsafe fn playback(win: HWND, path: PathBuf) {
    fn modify(f: impl FnOnce(&mut App)) {
        APP.with(|cell| f(cell.borrow_mut().as_mut().unwrap()))
    }
    let wait = |ms: u64| {
        let start = Instant::now();
        while start.elapsed().as_millis() < ms as u128 {
            let mut msg = zeroed();
            while PeekMessageW(&mut msg, win, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(15))
        }
    };
    let key = |k| {
        SendMessageW(win, WM_KEYDOWN, k, 0);
    };
    modify(|a| {
        a.settings.no_resume = true;
        a.queue = vec![];
        a.load(vec![path.clone()]);
    });
    for _ in 0..60 {
        wait(60);
        if inspect(|a| a.player.video() && a.player.time() > 100) {
            break;
        }
    }
    modify(|a| a.update());
    assert!(inspect(|a| a.player.video()));
    assert_eq!(inspect(|a| a.chapters.len()), 3);
    inspect(|a| {
        let _ = a.player.devices();
        assert!(a.player.dimensions().is_some());
    });
    for (w, h) in [(751, 531), (1220, 705), (960, 620)] {
        SetWindowPos(
            win,
            null_mut(),
            0,
            0,
            w,
            h,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        SendMessageW(win, WM_PAINT, 0, 0);
        let mut bounds = zeroed();
        GetClientRect(inspect(|a| a.screen), &mut bounds);
        assert_eq!((bounds.right, bounds.bottom), (w, h - HEAD - MENU_H - BAR));
        assert!(inspect(|a| a.player.video()));
    }
    modify(|a| a.feature(Feature::Show(Tab::Search)));
    for _ in 0..100 {
        wait(40);
        modify(|a| a.poll_dialogue());
        if inspect(|a| a.plus.dialogue.job.is_none()) {
            break;
        }
    }
    assert!(inspect(|a| a.plus.dialogue.tracks.len() >= 2));
    for ch in "playback".chars() {
        SendMessageW(win, WM_CHAR, ch as usize, 0);
    }
    assert!(inspect(|a| a
        .panel
        .rows
        .iter()
        .any(|r| r.name.contains("playback"))));
    key(27);
    key(120);
    click(win, Row(0));
    assert!(inspect(|a| a.plus.dialogue.native.is_some()));
    key(27);
    SendMessageW(win, WM_PAINT, 0, 0);
    modify(|a| {
        a.end_study();
        a.feature(Feature::Mark)
    });
    for ch in "Demo|word".chars() {
        SendMessageW(win, WM_CHAR, ch as usize, 0);
    }
    key(13);
    assert!(inspect(
        |a| a.settings.library.archive.marks[0].note == "word"
    ));
    key(27);
    key(119);
    SendMessageW(win, WM_PAINT, 0, 0);
    assert!(inspect(|a| a.plus.paths.contains(&path)));
    let item = inspect(|a| a.plus.paths.iter().position(|p| p == &path).unwrap());
    click(win, Plus(Feature::Show(Tab::Entry(item))));
    click(win, Row(2));
    assert!(inspect(|a| a
        .settings
        .library
        .archive
        .watched
        .contains(&path)));
    click(win, Dismiss);
    modify(|a| a.feature(Feature::CustomSize));
    for ch in "12".chars() {
        SendMessageW(win, WM_CHAR, ch as usize, 0);
    }
    key(13);
    assert_eq!(inspect(|a| a.editor.output.custom), 12);
    key(27);
    key(32);
    wait(400);
    modify(|a| a.tick_plus());
    assert!(inspect(|a| a.plus.fast));
    SendMessageW(win, WM_KEYUP, 32, 0);
    assert!(!inspect(|a| a.plus.fast));
    modify(|a| {
        a.feature(Feature::Replay);
        a.end_replay();
        a.feature(Feature::UndoSeek);
    });
    key(67);
    click(win, Row(1));
    wait(420);
    assert!(inspect(|a| a.player.time() >= 3900));
    modify(|a| {
        a.plus.captions = true;
        a.feature(Feature::EditLast);
        assert_eq!(a.editor.seq.clips.len(), 1);
        assert!(!a.editor.seq.cues.is_empty());
        a.editor = Default::default();
        a.player.seek(4000);
        if a.player.state() == 4 {
            a.player.pause()
        }
    });
    wait(450);
    if inspect(|a| a.player.state() == 4) {
        key(32);
        wait(200)
    }
    key(74);
    assert_eq!(inspect(|a| a.player.audio_delay()), -50);
    key(75);
    assert_eq!(inspect(|a| a.player.audio_delay()), 0);
    key(66);
    wait(670);
    key(66);
    assert!(inspect(|a| a.loop_b.is_some()));
    key(66);
    key(117);
    // Run fullscreen layout on the hidden player to avoid activating the desktop.
    modify(|a| {
        a.capture.height = 30;
        a.full = true;
        a.last_mouse = Instant::now();
    });
    let paint_and_measure = || {
        SendMessageW(win, WM_PAINT, 0, 0);
        let mut client = zeroed();
        GetClientRect(win, &mut client);
        let mut surface = zeroed();
        GetClientRect(inspect(|a| a.screen), &mut surface);
        assert_eq!(
            (surface.right, surface.bottom),
            (client.right, client.bottom)
        );
        client
    };
    let area = paint_and_measure();
    assert!(inspect(|a| a.hit(24, 11) == Classic(0)));
    let (left, width) = control_span(area.right, true);
    let seek = inspect(|a| a.hits.iter().find(|(_, k)| *k == Seek).unwrap().0);
    assert_eq!((seek.left, seek.right), (left + 12, left + width - 12));
    assert!(inspect(
        |a| a.clip.is_some() && a.hit(left + 22, area.bottom - 44) == Play
    ));
    modify(|a| {
        a.pressed = Seek;
        a.drag(area.right / 2);
        assert!((a.preview - a.player.length() / 2).abs() <= 1);
        a.pressed = None;
        a.preview = -1;
        a.last_mouse = Instant::now() - std::time::Duration::from_secs(3);
    });
    paint_and_measure();
    assert!(inspect(|a| a.idle_fullscreen()
        && a.hits.is_empty()
        && a.clip.is_none()));
    SendMessageW(win, WM_MOUSEMOVE, 0, (80 << 16) | 80);
    paint_and_measure();
    assert!(inspect(|a| !a.idle_fullscreen() && a.clip.is_some()));
    modify(|a| {
        a.full = false;
    });
    click(win, Step);
    wait(250);
    assert!(inspect(|a| a.player.state() == 4));
    modify(|a| a.poll_capture());
    click(win, Reverse);
    wait(400);
    modify(|a| a.poll_capture());
    assert!(inspect(|a| a.capture.cursor.is_some()));
    key(118);
    SendMessageW(win, WM_PAINT, 0, 0);
    assert!(inspect(|a| a.hits.iter().all(|(_, act)| *act != Seek)));
    assert!(inspect(|a| a.hits.iter().any(|(r, act)| *act
        == Edit(Op::Track(0))
        && r.bottom - r.top >= 40)));
    click(win, Edit(Op::Split));
    assert_eq!(inspect(|a| a.editor.seq.clips.len()), 2);
    click(win, Edit(Op::Text));
    for c in "A caption".chars() {
        SendMessageW(win, WM_CHAR, c as usize, 0);
    }
    key(13);
    assert!(inspect(|a| a.editor.seq.cues[0].text == "A caption"));
    click(win, Edit(Op::Font));
    assert!(inspect(|a| a.editor.seq.cues[0].pixel));
    click(win, Edit(Op::Undo));
    assert!(!inspect(|a| a.editor.seq.cues[0].pixel));
    click(win, Quick);
    modify(|a| a.capture.height = 30);
    click(win, Advanced);
    modify(|a| a.capture.height = 0);
    key(32);
    wait(300);
    key(89);
    assert!(inspect(|a| a.view.pin));
    key(89);
    key(73);
    assert!(inspect(|a| a.view.mini));
    let mut r = zeroed();
    GetClientRect(win, &mut r);
    assert_eq!(r.right, 384);
    key(73);

    modify(|a| {
        a.settings.prefs.night = true;
        a.settings.prefs.ink = 1;
        a.tool(Tool::Rotate)
    });
    for _ in 0..60 {
        wait(60);
        if inspect(|a| a.player.video() && a.player.time() > 100) {
            break;
        }
    }
    modify(|a| a.update());
    wait(500);
    let shot = path.with_file_name(format!("source-{}.png", std::process::id()));
    capture::snapshot(&path, 2000, &shot).unwrap();
    wait(500);
    let bytes = std::fs::read(&shot).unwrap();
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    eprintln!("Snapshot {width} x {height}");
    modify(|a| {
        a.settings.repeat = true;
        a.act(Sleep);
        a.activate(0, false);
        assert!(a.sleep_at_end);
        a.player.seek(a.player.length() - 600);
    });
    for _ in 0..60 {
        wait(60);
        modify(|a| a.update());
        if !inspect(|a| a.active) {
            break;
        }
    }
    assert!(inspect(|a| !a.active
        && !a.sleep_at_end
        && a.settings.repeat));
    modify(|a| {
        a.settings.repeat = false;
        a.tool(Tool::Aspect);
        a.tool(Tool::Zoom);
        a.tool(Tool::Crop);
        a.retire();
    });
    for _ in 0..200 {
        let mut clean = false;
        modify(|a| clean = a.player.collect());
        if clean {
            break;
        }
        wait(35)
    }
    assert!(width > height);
}

unsafe fn test_formats(win: HWND, dir: PathBuf) {
    let paths = files(vec![dir]);
    assert!(!paths.is_empty());
    for path in paths {
        let video = !title(&path).starts_with("silent.");
        APP.with(|s| s.borrow_mut().as_mut().unwrap().load(vec![path.clone()]));
        let start = Instant::now();
        loop {
            let mut msg = zeroed();
            while PeekMessageW(&mut msg, win, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            let ready = inspect(|a| {
                a.player.state() == 3 && a.player.time() > 0 && a.player.video() == video
            });
            if ready {
                break;
            }
            assert!(
                start.elapsed().as_secs() < 7,
                "Failed playback of {}",
                title(&path)
            );
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        eprintln!("Decoded {} in {:?}", title(&path), start.elapsed());
        APP.with(|s| {
            let mut app = s.borrow_mut();
            let a = app.as_mut().unwrap();
            if !video {
                a.mini();
                assert!(a.view.mini);
                a.mini();
            }
            a.retire()
        });
        while !APP.with(|s| s.borrow_mut().as_mut().unwrap().player.collect()) {
            let mut msg = zeroed();
            while PeekMessageW(&mut msg, win, 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(15))
        }
    }
}

unsafe fn test_addons(win: HWND) {
    use components::Kind::Media;
    assert!(!Media.available());
    let wait = || {
        let start = Instant::now();
        while inspect(|a| a.addons.job.is_some()) {
            APP.with(|v| v.borrow_mut().as_mut().unwrap().poll_addons());
            assert!(start.elapsed().as_secs() < 940);
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
    };
    let act = |action| APP.with(|s| s.borrow_mut().as_mut().unwrap().act(action));
    act(Quick);
    assert!(inspect(|a| a.panel.page == Page::Component(Media, false)));
    click(win, Row(1));
    assert!(!Media.available());
    act(Quick);
    click(win, Row(0));
    wait();
    assert!(Media.managed(), "{}", inspect(|a| a.panel.foot.clone()));
    assert!(inspect(|a| a.editor.open));
    act(Quick);
    act(Prefs);
    click(win, Row(0));
    assert!(inspect(|a| a.panel.page == Page::Addons));
    act(Act::Themes);
    assert_eq!(inspect(|a| a.panel.rows.len()), 11);
    click(win, Row(4));
    act(Prefs);
    click(win, Row(0));
    click(win, Row(0));
    click(win, Row(0));
    wait();
    assert!(!Media.available());
    assert_eq!(inspect(|a| a.settings.library.theme), 4);
    click(win, Dismiss);
}
