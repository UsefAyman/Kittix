use std::path::{Path, PathBuf};
pub fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
pub fn subtitle(p: &Path) -> bool {
    matches!(ext(p).as_str(), "srt" | "ass" | "ssa" | "vtt" | "sub")
}
pub fn title(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn key(p: &Path) -> String {
    let mut out = String::new();
    let mut digits = String::new();
    for ch in title(p).to_lowercase().chars().chain(['\0']) {
        if ch.is_ascii_digit() {
            digits.push(ch)
        } else {
            if !digits.is_empty() {
                let d = digits.trim_start_matches('0');
                out.push_str(&format!("{:08}{d}", d.len()));
                digits.clear()
            }
            out.push(ch)
        }
    }
    out
}
pub fn files(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut q = vec![];
    for p in paths {
        if p.is_dir() {
            let mut folder: Vec<_> = std::fs::read_dir(p)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|f| f.is_file() && crate::formats::supported(&ext(f)))
                .collect();
            folder.sort_by_cached_key(|p| key(p));
            q.extend(folder)
        } else if p.is_file() && !subtitle(&p) {
            q.push(p)
        }
    }
    q
}
pub fn clock(ms: i64) -> String {
    let t = ms.max(0) / 1000;
    format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn episode_order() {
        assert!(key(Path::new("Show S1E2.mkv")) < key(Path::new("Show S1E10.mkv")))
    }
    #[test]
    fn time() {
        assert_eq!(clock(3723000), "01:02:03");
        assert_eq!(clock(-1), "00:00:00")
    }
    #[test]
    fn subs() {
        assert!(subtitle(Path::new("Show.EN.SRT")))
    }
}
