use super::*;
use panel::Cmd::{self, *};
#[derive(Copy, Clone)]
pub enum Choice {
    Theme,
    Alignment,
    Hide,
    Sound,
    Finish,
    Register,
}
impl App {
    pub fn welcome(&mut self, setup: bool) {
        let p = &mut self.panel;
        if !setup {
            p.caption = "Welcome to Kittix     1 / 2".into();
            p.push(
                "Make it yours",
                "Next >",
                Cmd::Configure(Choice::Theme),
                false,
            );
            p.push(
                associations::default_label(),
                "Choose formats",
                Configure(Choice::Register),
                false,
            );
            for (name, hint) in [
                ("Play local movies, episodes and music", "Ctrl+O"),
                ("Pick a pixel-art theme", "11 styles"),
                ("Cut scenes and add captions", "Quick Edit   F7"),
                ("Save source-size PNGs and record clips", "Advanced   F6"),
                ("Search the dialogue and jump to a line", "Ctrl+F"),
            ] {
                p.push(name, hint, Empty, false)
            }
            p.push("Skip setup", "", Configure(Choice::Finish), false);
            p.foot = if components::Kind::Media.available() {
                "Your media stays on this PC."
            } else {
                "Editing, recording and search use optional Media Tools."
            }
            .into();
        } else {
            p.caption = "Make it yours     2 / 2".into();
            let l = &self.settings.library;
            let toggle = |on| if on { "ON" } else { "OFF" };
            p.push(
                "Theme",
                NAMES[l.theme % NAMES.len()],
                PageLink(Page::Picker),
                false,
            );
            p.push(
                "Playback controls",
                if l.center { "Center" } else { "Left" },
                Configure(Choice::Alignment),
                false,
            );
            p.push(
                "Auto-hide in fullscreen",
                toggle(!l.keep_controls),
                Configure(Choice::Hide),
                !l.keep_controls,
            );
            p.push(
                "Button sounds",
                toggle(l.sfx),
                Configure(Choice::Sound),
                l.sfx,
            );
            p.push(
                associations::default_label(),
                "Choose formats",
                Configure(Choice::Register),
                false,
            );
            p.push("Finish setup", "Done", Configure(Choice::Finish), false);
            p.push("Back", "<", PageLink(Page::Welcome(false)), false);
            p.foot = "Changes preview immediately. Reopen from Help anytime.".into()
        }
    }
    pub unsafe fn configure(&mut self, c: Choice, i: usize) {
        use Choice::*;
        let page = self.panel.page;
        let l = &mut self.settings.library;
        match c {
            Theme => {
                self.page(Page::Welcome(true));
                return;
            }
            Alignment => l.center = !l.center,
            Hide => l.keep_controls = !l.keep_controls,
            Sound => l.sfx = !l.sfx,
            Register => {
                self.panel.foot = if !self.smoke
                    && std::env::current_exe()
                        .and_then(|exe| associations::choose(&exe))
                        .is_err()
                {
                    "Cannot open the format picker. Try again from Preferences."
                } else {
                    "Select file types and confirm them in Windows."
                }
                .into();
                return;
            }
            Finish => {
                l.welcomed = true;
                if !self.smoke {
                    self.settings.save()
                }
                self.panel.dismiss();
                return;
            }
        }
        if !self.smoke {
            self.settings.save()
        }
        self.page(page);
        self.panel.focus(i)
    }
}
// A short decaying button click. PlaySound retains the buffer asynchronously.
pub fn click() {
    static SOUND: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let wav = SOUND.get_or_init(|| {
        let mut out = b"RIFF".to_vec();
        out.extend(436u32.to_le_bytes());
        out.extend(b"WAVEfmt ");
        for n in [16u32, 0x10001, 16000, 16000, 0x80001] {
            out.extend(n.to_le_bytes())
        }
        out.extend(b"data");
        out.extend(400u32.to_le_bytes());
        for n in 0..400 {
            let amp = (400 - n) / 26;
            out.push((if n % 17 < 7 { 128 + amp } else { 128 - amp }) as u8)
        }
        out
    });
    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(sound: *const u8, module: usize, flags: u32) -> i32;
    }
    unsafe {
        PlaySoundW(wav.as_ptr(), 0, 7);
    }
}
