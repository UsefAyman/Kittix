use super::*;
use panel::Cmd::Do;
use Feature::*;
fn season(p: &std::path::Path) -> Option<String> {
    series::series(p).map(|(name, n, _)| format!("{name}  /  S{n:02}"))
}
impl App {
    pub fn collection_menu(&mut self, tab: Tab) {
        let lib = &self.settings.library;
        let ar = &lib.archive;
        let p = &mut self.panel;
        let x = &mut self.plus;
        match tab {
            Tab::Collection => {
                let mut paths = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for f in lib
                    .recent
                    .iter()
                    .chain(ar.added.iter())
                    .chain(ar.groups.iter().map(|(p, _)| p))
                    .chain(ar.marks.iter().map(|m| &m.path))
                    .chain(self.queue.iter())
                {
                    if !seen.insert(f) {
                        continue;
                    }
                    let keep = match x.filter.as_str() {
                        "" => true,
                        "Continue" => self.settings.resume(f) > 0,
                        "Favorites" => lib.pins.contains(f),
                        "Watched" => ar.watched.contains(f),
                        "Unwatched" => !ar.watched.contains(f),
                        group => {
                            ar.groups.iter().any(|(q, n)| q == f && group == n)
                                || season(f).as_deref() == Some(group)
                        }
                    };
                    if keep {
                        paths.push(f.clone())
                    }
                }
                if !matches!(x.filter.as_str(), "Continue" | "Favorites") {
                    paths.sort_by_cached_key(|f| (season(f), media::key(f)))
                }
                x.paths = paths;
                p.caption = if x.filter.is_empty() {
                    "Tape Collection".into()
                } else {
                    x.filter.clone()
                };
                p.foot = "Enter: play    Space: details    Esc: back".into();
                for (i, f) in x.paths.iter().enumerate() {
                    p.push(title(f), "", Do(OpenTape(i)), false)
                }
            }
            Tab::Groups => {
                p.caption = "Collections and seasons".into();
                x.groups = vec![
                    "".into(),
                    "Continue".into(),
                    "Favorites".into(),
                    "Watched".into(),
                    "Unwatched".into(),
                ];
                let mut more = std::collections::BTreeSet::new();
                more.extend(ar.groups.iter().map(|(_, g)| g.clone()));
                more.extend(
                    lib.recent
                        .iter()
                        .chain(ar.added.iter())
                        .chain(self.queue.iter())
                        .filter_map(|f| season(f)),
                );
                x.groups.extend(more);
                for (i, g) in x.groups.iter().enumerate() {
                    p.push(
                        if i == 0 { "All tapes" } else { g },
                        "",
                        Do(Filter(i)),
                        *g == x.filter,
                    )
                }
            }
            Tab::Entry(i) => {
                let Some(f) = x.paths.get(i) else { return };
                p.caption = title(f);
                p.push(
                    "Play",
                    clock(self.settings.resume(f)),
                    Do(OpenTape(i)),
                    false,
                );
                p.push(
                    if lib.pins.contains(f) {
                        "Unpin"
                    } else {
                        "Pin favorite"
                    },
                    "",
                    Do(Pin(i)),
                    false,
                );
                p.push(
                    if ar.watched.contains(f) {
                        "Mark unwatched"
                    } else {
                        "Mark watched"
                    },
                    "",
                    Do(Watched(i)),
                    false,
                );
                p.push(
                    "Set collection",
                    ar.groups
                        .iter()
                        .find(|(q, _)| q == f)
                        .map_or("Choose", |(_, n)| n.as_str()),
                    Do(Group(i)),
                    false,
                );
                if let Some(label) = season(f) {
                    p.push(label, "Season", Do(GroupSeason(i)), false)
                }
                for (n, m) in ar.marks.iter().enumerate().filter(|(_, m)| m.path == *f) {
                    p.push(&m.name, clock(m.time), Do(PlayMark(n)), false)
                }
                if ar.added.contains(f) {
                    p.push("Remove from added tapes", "", Do(RemoveTape(i)), false)
                }
                p.push("Back to tapes", "", Do(Show(Tab::Collection)), false)
            }
            _ => {}
        }
    }
    pub unsafe fn collection_action(&mut self, f: Feature) {
        let x = &mut self.plus;
        let lib = &mut self.settings.library;
        match f {
            RemoveTape(i) => {
                if let Some(f) = x.paths.get(i) {
                    lib.archive.added.retain(|q| q != f)
                }
            }
            Browse => {
                self.panel.dismiss();
                self.act(CollectFiles);
                return;
            }
            Continue => x.filter = "Continue".into(),
            Filter(i) => x.filter = x.groups.get(i).cloned().unwrap_or_default(),
            Random => {
                let available: Vec<_> = x
                    .paths
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.is_file())
                    .map(|(i, _)| i)
                    .collect();
                if available.is_empty() {
                    self.panel.foot = "No available tapes".into();
                    return;
                }
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos() as usize;
                let i = available[seed % available.len()];
                self.collection_action(OpenTape(i));
                return;
            }
            OpenTape(i) | Pin(i) | Group(i) | Watched(i) | GroupSeason(i) => {
                let Some(path) = x.paths.get(i).cloned() else {
                    return;
                };
                match f {
                    OpenTape(_) => {
                        if path.is_file() {
                            self.load(vec![path])
                        } else {
                            self.panel.foot = "File unavailable".into()
                        }
                        return;
                    }
                    Pin(_) => {
                        lib.visit(path.clone());
                        if !lib.pin(&path) {
                            self.panel.foot = "Enable history or free a pin".into();
                            return;
                        }
                    }
                    Watched(_) => {
                        let ar = &mut lib.archive;
                        if ar.watched.contains(&path) {
                            ar.watched.retain(|q| q != &path)
                        } else {
                            ar.watched.push(path)
                        }
                    }
                    Group(_) => {
                        x.paste = lib
                            .archive
                            .groups
                            .iter()
                            .find(|(q, _)| *q == path)
                            .map(|(_, n)| n.clone())
                            .unwrap_or_default();
                        x.input = Some(Err(path));
                        self.page(Page::Plus(Tab::Input));
                        return;
                    }
                    _ => x.filter = season(&path).unwrap_or_default(),
                }
            }
            _ => return,
        }
        self.plus.offset = 0;
        self.persist();
        self.page(Page::Plus(Tab::Collection))
    }
    pub unsafe fn collection_key(&mut self, k: u32) -> bool {
        let i = self.panel.pos;
        let cols = self.plus.columns.max(1);
        let n = match k {
            37 => i.saturating_sub(1),
            39 => i + 1,
            38 => i.saturating_sub(cols),
            40 => i + cols,
            32 if i < self.plus.paths.len() => {
                self.page(Page::Plus(Tab::Entry(i)));
                return true;
            }
            8 => {
                self.collection_action(Filter(0));
                return true;
            }
            _ => return false,
        };
        self.panel.focus(n);
        true
    }
}
