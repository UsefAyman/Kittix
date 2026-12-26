use super::*;
use std::path::Path;
pub fn series(p: &Path) -> Option<(String, u32, u32)> {
    let s = p.file_stem()?.to_str()?.to_lowercase();
    let b = s.as_bytes();
    for (i, ch) in s.char_indices() {
        if i > 0 && b[i - 1].is_ascii_alphanumeric() {
            continue;
        }
        let start = if ch == 's' { i + 1 } else { i };
        let n = b[start..].iter().take_while(|c| c.is_ascii_digit()).count();
        if !(1..=2).contains(&n) || b.get(start + n) != Some(if ch == 's' { &b'e' } else { &b'x' })
        {
            continue;
        }
        let j = start + n + 1;
        let len = b[j..].iter().take_while(|c| c.is_ascii_digit()).count();
        if !(1..=3).contains(&len) {
            continue;
        }
        let name = s[..i]
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        return Some((
            name,
            s[start..start + n].parse().ok()?,
            s[j..j + len].parse().ok()?,
        ));
    }
    Option::None
}
fn video(p: &Path) -> bool {
    crate::formats::VIDEO.contains(&ext(p).as_str())
}
pub fn episodes(path: &Path) -> Option<(Vec<PathBuf>, usize)> {
    if !video(path) {
        return Option::None;
    }
    let (name, season, selected) = series(path)?;
    let mut map = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(path.parent()?).ok()?.flatten() {
        let f = entry.path();
        if !video(&f) || !f.is_file() {
            continue;
        }
        if let Some((title, s, e)) = series(&f) {
            if title == name && s == season {
                map.entry(e).or_insert(f);
            }
        }
    }
    map.insert(selected, path.to_owned());
    let i = map.keys().position(|e| *e == selected)?;
    Some((map.into_values().collect(), i))
}
pub fn sidecars(path: &Path) -> Vec<PathBuf> {
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let mut found = Vec::new();
    if let Some(dir) = path.parent() {
        for folder in [dir.to_owned(), dir.join("Subs"), dir.join("Subtitles")] {
            for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let f = e.path();
                if !subtitle(&f) || !f.is_file() {
                    continue;
                }
                let name = f
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();
                if name == stem || name.strip_prefix(&stem).is_some_and(|s| s.starts_with('.')) {
                    found.push(f)
                }
            }
        }
    }
    found.sort_by_key(|p| title(p).len());
    found
}
#[test]
fn matching() {
    assert_eq!(
        series(Path::new("My.Show.S01E02.1080p.mkv")),
        series(Path::new("my show 1x02.mp4"))
    );
    assert!(series(Path::new("movie.2021.1080p.mkv")).is_none());
    assert_ne!(
        series(Path::new("Show S02E02.mkv")),
        series(Path::new("Show S01E02.mkv"))
    );
}
