use super::*;
use crate::edit::{Clip, Editor, Op::*};
#[test]
fn split_trim_reorder_and_undo() {
    let mut e = Editor {
        width: 1000,
        ..Default::default()
    };
    e.seq.clips.push(Clip {
        path: "sample.mp4".into(),
        start: 1000,
        end: 11000,
    });
    e.seq.at = 4000;
    e.action(Split, true);
    assert_eq!(e.seq.clips[1].start, 5000);
    e.seq.at = 6000;
    e.action(In, true);
    assert_eq!(e.seq.total(), 8000);
    e.begin(Track(1), 700);
    e.release(30);
    assert_eq!(e.seq.clips[0].start, 7000);
    e.action(Undo, true);
    assert_eq!(e.seq.clips[0].start, 1000);
    e.seq.at = 6500;
    e.action(Out, true);
    assert_eq!(e.seq.total(), 6500);
    e.action(Delete, true);
    assert_eq!(e.seq.total(), 4000);
    e.seq.at = 0;
    e.action(Text, true);
    e.draft = Some("Test".into());
    e.action(Done, true);
    e.begin(Cue(0, 0), 100);
    e.release(350);
    assert_eq!(e.seq.cues[0].start, 1000);
    e.begin(Cue(0, 1), 1010);
    e.release(760);
    assert_eq!(e.seq.cues[0].end, 3000);
    e.action(Delete, true);
    assert!(e.seq.cues.is_empty());
}
#[test]
#[ignore = "requires a clip and FFmpeg"]
fn edited_exports() {
    let p = PathBuf::from(std::env::var_os("MOONREEL_TEST_CLIP").unwrap());
    let second = std::env::var_os("MOONREEL_TEST_SECOND")
        .map(PathBuf::from)
        .unwrap_or(p.clone());
    let mut e = Editor::default();
    for path in [p.clone(), second] {
        let mut c = render::import(path).unwrap();
        c.start = 250;
        c.end = 1250;
        e.seq.clips.push(c);
    }
    e.seq.cues.push(edit::Cue {
        text: "We're 100%: [on]".into(),
        start: 200,
        end: 800,
        pixel: false,
    });
    e.seq.cues.push(edit::Cue {
        text: "Hello!".into(),
        start: 1100,
        end: 1850,
        pixel: true,
    });
    for ext in ["webp", "mp4"] {
        let out = p.with_file_name(format!("styled-{}.{ext}", std::process::id()));
        let opt = clips::Output {
            cap: 1,
            custom: 0,
            shape: 3,
            frame: Some(ui::frame_colors(7)),
        };
        render::export_with(e.seq.clone(), &out, &e.progress, opt).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        if ext == "webp" {
            assert_eq!(&bytes[8..12], b"WEBP");
            assert!(bytes.windows(4).any(|w| w == b"ANIM"))
        } else {
            let (_, w, h, _) = render::probe(&out).unwrap();
            assert_eq!(w * 16, h * 9);
            assert!(bytes.len() < 10000000)
        }
    }
    for ext in ["mp4", "gif"] {
        let path = p.with_file_name(format!("edited-{}.{ext}", std::process::id()));
        render::export(e.seq.clone(), &path, ext == "gif", &e.progress).unwrap();
        let (length, w, h, audio) = render::probe(&path).unwrap();
        assert!((length - 2000).abs() < 150, "{length}");
        assert_eq!((w, h, audio), (640, 360, ext == "mp4"));
        eprintln!("Validated {} at {}ms", path.display(), length)
    }
}
