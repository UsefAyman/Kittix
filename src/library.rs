use super::*;
use serde::{Deserialize, Serialize};
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub welcomed: bool,
    pub center: bool,
    pub sfx: bool,
    pub keep_controls: bool,
    pub archive: extras::Archive,
    pub reading: extras::Reading,
    pub exact_resume: bool,
    pub recent: Vec<PathBuf>,
    pub pins: Vec<PathBuf>,
    pub mix: Vec<PathBuf>,
    pub mix_index: usize,
    pub tracks: Vec<(PathBuf, bool, i32)>,
    pub external: Vec<(PathBuf, PathBuf)>,
    pub no_series: bool,
    pub no_match: bool,
    pub no_history: bool,
    pub no_gestures: bool,
    pub bindings: Vec<(u32, u32)>,
    pub theme: usize,
    pub intermission: bool,
}
impl Library {
    pub fn restore_mix(
        &self,
        available: impl Fn(&std::path::Path) -> bool,
    ) -> Option<(Vec<PathBuf>, usize)> {
        let mut queue = Vec::new();
        let mut index = 0;
        for (n, p) in self.mix.iter().enumerate() {
            if available(p) {
                if n < self.mix_index {
                    index += 1
                }
                queue.push(p.clone());
            }
        }
        let last = queue.len().checked_sub(1)?;
        Some((queue, index.min(last)))
    }
    pub fn visit(&mut self, p: PathBuf) {
        if self.no_history {
            return;
        }
        self.recent.retain(|q| q != &p);
        self.recent.insert(0, p);
        self.sort_shelf();
        self.recent.truncate(50);
        self.tracks
            .retain(|(path, _, _)| self.recent.contains(path));
        self.external.retain(|(path, _)| self.recent.contains(path));
    }
    fn sort_shelf(&mut self) {
        self.recent.sort_by_key(|p| !self.pins.contains(p));
    }
    pub fn pin(&mut self, p: &PathBuf) -> bool {
        if self.pins.contains(p) {
            self.pins.retain(|q| q != p)
        } else if self.pins.len() < 12 && self.recent.contains(p) {
            self.pins.push(p.clone())
        } else {
            return false;
        }
        self.sort_shelf();
        true
    }
    pub fn bind(&mut self, action: u32, key: u32) {
        let prior = self.key(action);
        let other = self.translate(key);
        self.bindings
            .retain(|(k, v)| *k != key && *k != prior && *v != action && *v != other);
        if action != key {
            self.bindings.push((key, action))
        }
        if other != prior {
            self.bindings.push((prior, other))
        }
    }
    pub fn translate(&self, key: u32) -> u32 {
        self.bindings
            .iter()
            .find(|x| x.0 == key)
            .map_or(key, |v| v.1)
    }
    pub fn key(&self, action: u32) -> u32 {
        self.bindings
            .iter()
            .find(|x| x.1 == action)
            .map_or(action, |v| v.0)
    }
    pub fn hint(&self, c: char) -> String {
        char::from_u32(self.key(c as u32)).unwrap_or(c).to_string()
    }
}
pub const ACTIONS: &[(char, &str)] = &[
    ('N', "Next episode"),
    ('P', "Previous episode"),
    ('M', "Mute"),
    ('S', "Stop"),
    ('F', "Fullscreen"),
    ('A', "Audio"),
    ('V', "Subtitles"),
    ('L', "Queue"),
    ('C', "Chapters"),
    ('T', "Playback tools"),
    ('I', "Mini player"),
    ('Y', "Always on top"),
    ('X', "Screenshot"),
    ('B', "Loop"),
    ('J', "Audio earlier"),
    ('K', "Audio later"),
    ('G', "Subtitles earlier"),
    ('H', "Subtitles later"),
    ('R', "Tape shelf"),
];
impl App {
    pub fn load_sub(&mut self, sub: PathBuf) {
        if !self.active || !self.player.subtitle(&sub) {
            self.note("Subtitle unavailable");
            return;
        }
        self.end_study();
        self.plus.sidecar = Some(sub.clone());
        self.plus.dialogue = Default::default();
        let path = &self.queue[self.index];
        let lib = &mut self.settings.library;
        if !lib.no_history {
            lib.external.retain(|(p, _)| p != path);
            lib.external.insert(0, (path.clone(), sub));
            lib.tracks.retain(|(p, s, _)| p != path || !*s)
        }
        self.note("Subtitle added");
    }
    pub fn restore_tracks(&mut self) {
        let p = &self.queue[self.index];
        let l = &self.settings.library;
        if let Some((_, s)) = l.external.iter().find(|(f, s)| f == p && s.exists()) {
            self.player.subtitle(s);
        } else if !l.no_match && self.player.tracks(true).1.is_empty() {
            if let Some(s) = series::sidecars(p).first() {
                self.player.subtitle(s);
            }
        }
        for (_, sub, id) in l.tracks.iter().filter(|(q, _, _)| q == p) {
            if *id < 0 || self.player.tracks(*sub).1.iter().any(|(k, _)| k == id) {
                self.player.select(*sub, *id);
            }
        }
    }
    pub unsafe fn media_key(&mut self, id: u32) -> bool {
        let cmd = match id {
            11 => Next,
            12 => Prev,
            13 => Stop,
            14 => Play,
            _ => return false,
        };
        self.act(cmd);
        true
    }
}
#[test]
fn keys_swap() {
    let mut l = Library::default();
    l.bind(78, 80);
    assert_eq!(l.translate(78), 80);
    assert_eq!(l.translate(80), 78);
    l.bind(78, 78);
    assert!(l.bindings.is_empty());
}
#[test]
fn mix_preserves_duplicates_and_skips_unavailable_files() {
    let mut l = Library {
        mix: ["a", "b", "b", "c"].map(PathBuf::from).to_vec(),
        mix_index: 2,
        ..Default::default()
    };
    let (q, i) = l.restore_mix(|p| p != std::path::Path::new("a")).unwrap();
    assert_eq!(i, 1);
    assert_eq!(q, ["b", "b", "c"].map(PathBuf::from));
    assert_eq!(
        l.restore_mix(|p| p != std::path::Path::new("b")).unwrap().1,
        1
    );
    l.mix_index = 3;
    assert_eq!(
        l.restore_mix(|p| p != std::path::Path::new("c")).unwrap().1,
        2
    );
    assert!(l.restore_mix(|_| false).is_none());
}
#[test]
fn pins_survive_history_limit() {
    let mut l = Library::default();
    let p = PathBuf::from("movie");
    l.visit(p.clone());
    assert!(l.pin(&p));
    for i in 0..65 {
        l.visit(i.to_string().into())
    }
    assert_eq!(l.recent.len(), 50);
    assert_eq!(l.recent[0], p);
    assert!(l.pin(&p));
    assert!(l.pins.is_empty());
}
#[test]
fn unique_history() {
    let mut l = Library::default();
    for p in ["one", "two", "one"] {
        l.visit(p.into())
    }
    assert_eq!(l.recent, vec![PathBuf::from("one"), PathBuf::from("two")]);
}
