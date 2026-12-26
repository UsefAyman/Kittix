use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub volume: i32,
    #[serde(default)]
    pub seen_version: String,
    #[serde(default)]
    pub no_updates: bool,
    #[serde(default)]
    pub auto_download: bool,
    #[serde(default)]
    pub library: crate::library::Library,
    #[serde(default)]
    pub prefs: crate::tools::Preferences,
    #[serde(default)]
    pub no_next: bool,
    #[serde(default)]
    pub no_resume: bool,
    #[serde(default)]
    pub repeat: bool,
    #[serde(default)]
    lengths: Vec<(PathBuf, i64)>,
    positions: Vec<(PathBuf, i64)>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 65,
            seen_version: String::new(),
            no_updates: false,
            auto_download: false,
            positions: vec![],
            lengths: vec![],
            prefs: Default::default(),
            library: Default::default(),
            no_next: false,
            no_resume: false,
            repeat: false,
        }
    }
}
fn replace_settings(file: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    fs::create_dir_all(file.parent().unwrap())?;
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let written = out.write_all(data).and_then(|_| out.sync_all());
    drop(out);
    let result = written.and_then(|_| fs::rename(&tmp, file));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn file() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("Kittix")
            .join("settings.json"),
    )
}
impl Settings {
    pub fn load() -> Self {
        file()
            .and_then(|f| fs::read(f).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(f) = file() {
            if let Ok(data) = serde_json::to_vec_pretty(self) {
                let _ = replace_settings(&f, &data);
            }
        }
    }
    pub fn forget(&mut self) {
        self.positions.clear();
        self.library.archive = Default::default();
        self.lengths.clear();
        self.library.pins.clear();
        self.library.recent.clear();
        self.library.mix.clear();
        self.library.mix_index = 0;
        self.library.tracks.clear();
        self.library.external.clear();
    }
    pub fn resume(&self, p: &Path) -> i64 {
        self.positions
            .iter()
            .find(|(k, _)| k == p)
            .map_or(0, |(_, t)| *t)
    }
    pub fn progress(&self, p: &Path) -> i32 {
        let time = self.resume(p);
        self.lengths
            .iter()
            .find(|(q, len)| q == p && *len > 0)
            .map_or(0, |(_, len)| {
                (time.saturating_mul(100) / len).clamp(0, 100) as i32
            })
    }
    pub fn record(&mut self, p: &Path, t: i64, len: i64) {
        self.positions.retain(|(k, _)| k != p);
        self.lengths.retain(|(k, _)| k != p);
        if t >= 15000 && len - t > 30000 {
            self.positions.insert(0, (p.to_owned(), t));
            self.lengths.insert(0, (p.to_owned(), len));
            self.lengths.truncate(50);
            self.positions.truncate(50)
        }
    }
}
#[test]
fn replace_keeps_previous_settings_when_staging_fails() {
    let dir = std::env::temp_dir().join(format!(
        "kittix-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = dir.join("settings.json");
    replace_settings(&path, b"one").unwrap();
    replace_settings(&path, b"two").unwrap();
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, b"busy").unwrap();
    assert!(replace_settings(&path, b"three").is_err());
    assert_eq!(fs::read(&path).unwrap(), b"two");
    fs::remove_file(tmp).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
#[test]
fn resume_rules() {
    let mut s = Settings {
        volume: 30,
        seen_version: String::new(),
        no_updates: false,
        auto_download: false,
        positions: vec![],
        lengths: vec![],
        prefs: Default::default(),
        library: Default::default(),
        no_next: false,
        no_resume: false,
        repeat: false,
    };
    let p = Path::new("film");
    s.record(p, 25000, 120000);
    assert_eq!(s.resume(p), 25000);
    assert_eq!(s.progress(p), 20);
    s.record(p, 116000, 120000);
    assert_eq!(s.resume(p), 0)
}
#[test]
fn previous_version_settings_load() {
    let original = r#"{"volume":39,"positions":[["episode",50000]]}"#;
    let s: Settings = serde_json::from_str(original).unwrap();
    assert_eq!(s.volume, 39);
    assert_eq!(s.resume(Path::new("episode")), 50000);
    assert!(!s.no_next && !s.no_resume && !s.repeat);
}
