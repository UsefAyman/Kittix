use super::*;
pub(crate) const NAMES: [&str; 11] = [
    "Midnight",
    "Matcha",
    "Strawberry Milk",
    "VHS Sunset",
    "Neon Arcade",
    "Tidal Pool",
    "Campfire",
    "Honeycomb",
    "Fern Hollow",
    "Cherry Pop",
    "Star Atlas",
];
// Original 1-bit sprites. Arcades use outlined tubes, Tidal Pool rounded
// shells, and Campfire stepped woodcut shapes.
pub(super) fn sprite(id: usize, cmd: Act, on: bool) -> Option<std::borrow::Cow<'static, [u16]>> {
    if id >= 4 {
        return PACK.with_borrow(|pack| {
            let p = pack.as_ref()?;
            let key = format!("{id}-{cmd:?}");
            p.icons
                .get(&format!("{key}-{on}"))
                .or_else(|| p.icons.get(&format!("{key}-_")))
                .cloned()
                .map(std::borrow::Cow::Owned)
        });
    }
    let mask: &'static [u16] = match (id, cmd, on) {
        (1, Play, false) => &[0x180, 0x1e0, 0x1f8, 0x1fe, 0x1ff, 0x1fe, 0xfc, 0x78, 0x30],
        (1, Play, true) => &[0xc3, 0x1c7, 0x1c7, 0x1c7, 0x1c7, 0x1c7, 0x1c7, 0x1c7, 0x186],
        (1, Stop, _) => &[0x3f, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xfe, 0xfc],
        (1, Next, _) => &[0x421, 0x631, 0x739, 0x7bd, 0x7ff, 0x3df, 0x1cf, 0x87],
        (1, Mute, false) => &[0x84, 0x182, 0x386, 0x78a, 0xf8a, 0x78a, 0x386, 0x182, 0x84],
        (1, Mute, true) => &[0x82, 0x181, 0x38a, 0x784, 0xf8a, 0x781, 0x382, 0x180, 0x80],
        (1, List, _) => &[0x23c, 0x67e, 0x23c, 0x0, 0x23c, 0x67e, 0x23c],
        (1, Sub, _) => &[
            0x3ff, 0x7ff, 0x401, 0x5ad, 0x401, 0x56d, 0x401, 0x7fe, 0x300, 0x200,
        ],
        (1, Full, false) => &[0x3fc, 0x400, 0x800, 0x800, 0x0, 0x1, 0x1, 0x2, 0x3fc],
        (1, Full, true) => &[0x81, 0x181, 0x381, 0x0, 0x0, 0x207, 0x206, 0x204],
        (1, More, _) => &[0x222, 0x777, 0x666, 0x444],
        (1, Prev, _) => &[0x421, 0x463, 0x4e7, 0x5ef, 0x7ff, 0x7de, 0x79c, 0x708],
        (2, Play, false) => &[
            0x300, 0x780, 0x7e0, 0x7f8, 0x7fe, 0x7ff, 0x7fe, 0x7f8, 0x7e0, 0x780, 0x300,
        ],
        (2, Play, true) => &[0x84, 0x1ce, 0x3ff, 0x3ff, 0x1ce, 0x1ce, 0x1ce, 0x1ce, 0x84],
        (2, Stop, _) => &[0xee, 0x1ff, 0x1ff, 0x1ff, 0xfe, 0x7c, 0x38, 0x10],
        (2, Next, _) => &[0x622, 0x777, 0xfff, 0xfff, 0x777, 0x622],
        (2, Mute, false) => &[0x182, 0x3c5, 0x7ed, 0xfee, 0xfee, 0x7ed, 0x3c5, 0x182],
        (2, Mute, true) => &[0x182, 0x3c0, 0x7ea, 0xfe4, 0xfe4, 0x7ea, 0x3c0, 0x182],
        (2, List, _) => &[0x50, 0x0, 0xf7e, 0xf7e, 0x0, 0xf7e, 0xf7e],
        (2, Sub, _) => &[
            0x3fc, 0x7fe, 0xfff, 0xccf, 0x801, 0xccf, 0xfff, 0x7fe, 0x3fc, 0x60,
        ],
        (2, Full, false) => &[0x60c, 0xf1e, 0x60c, 0x0, 0x0, 0x60c, 0xf1e, 0x60c],
        (2, Full, true) => &[0x108, 0x39c, 0x108, 0x0, 0x108, 0x39c, 0x108],
        (2, More, _) => &[0xaaa, 0xfff, 0x666],
        (2, Prev, _) => &[0x446, 0xeee, 0xfff, 0xfff, 0xeee, 0x446],
        (3, Play, false) => &[
            0xc00, 0xf00, 0x0, 0xfc0, 0xff0, 0x0, 0xffc, 0xfff, 0x0, 0xff0, 0xfc0, 0x0, 0xf00,
            0xc00,
        ],
        (3, Play, true) => &[
            0x39c, 0x39c, 0x0, 0x39c, 0x39c, 0x0, 0x39c, 0x39c, 0x0, 0x39c, 0x39c,
        ],
        (3, Stop, _) => &[0x3ff, 0x3ff, 0x0, 0x3ff, 0x3ff, 0x0, 0x3ff, 0x3ff],
        (3, Next, _) => &[0xc63, 0xe73, 0x0, 0xf7b, 0xfff, 0xf7b, 0x0, 0xe73, 0xc63],
        (3, Mute, false) => &[0x181, 0x382, 0x0, 0xf8a, 0xf8a, 0xf8a, 0x0, 0x382, 0x181],
        (3, Mute, true) => &[0x182, 0x384, 0x0, 0xf88, 0xf90, 0xfa0, 0x0, 0x3c0, 0x180],
        (3, List, _) => &[0xfff, 0x7ff, 0x0, 0x3ff, 0x1ff, 0x0, 0xff, 0x7f],
        (3, Sub, _) => &[0xfff, 0x0, 0x801, 0xb75, 0x801, 0xadd, 0x801, 0x0, 0xfff],
        (3, Full, false) => &[0xfff, 0x0, 0x801, 0x801, 0x0, 0x801, 0x801, 0x0, 0xfff],
        (3, Full, true) => &[0x1f8, 0x0, 0x108, 0x108, 0x0, 0x108, 0x108, 0x0, 0x1f8],
        (3, More, _) => &[0xeee, 0x0, 0xeee],
        (3, Prev, _) => &[0xc63, 0xce7, 0x0, 0xdef, 0xfff, 0xdef, 0x0, 0xce7, 0xc63],
        _ => return Option::None,
    };
    Some(std::borrow::Cow::Borrowed(mask))
}
impl Canvas {
    pub(super) unsafe fn handle(&self, id: usize, x: i32, y: i32, hot: bool) {
        if (1..=3).contains(&id) {
            let mark: &[u16] = match id {
                1 => &[3, 15, 63, 127, 255, 247, 230, 204, 24],
                2 => &[198, 495, 511, 511, 254, 124, 56, 16],
                _ => &[511, 511, 0, 511, 511, 0, 511, 511],
            };
            self.fill(x - 5, y - 5, 11, 11, INK);
            self.icon(x, y, mark, if hot { TEXT } else { GOLD });
            self.fill(x - 2, y - 2, 2, 1, MINT);
            return;
        }
        if (7..=10).contains(&id) {
            let (silhouette, detail, offset): (&[u16], &[u16], i32) = match id {
                7 => (
                    &[124, 254, 254, 511, 511, 511, 254, 254, 124],
                    &[28, 62, 119, 99, 119, 62, 28],
                    0,
                ),
                8 => (
                    &[7, 31, 127, 251, 247, 239, 223, 191, 126, 120, 128],
                    &[1, 2, 4, 8, 16, 32],
                    0,
                ),
                9 => (
                    &[396, 990, 1023, 1023, 1023, 510, 252, 120, 48],
                    &[6, 12],
                    -2,
                ),
                _ => (
                    &[32, 32, 112, 248, 508, 2047, 508, 248, 112, 32, 32],
                    &[4, 14, 31, 14, 4],
                    0,
                ),
            };
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                self.icon(x + dx, y + dy, silhouette, INK)
            }
            self.icon(x, y, silhouette, if hot { TEXT } else { GOLD });
            self.icon(
                x + offset,
                y + offset,
                detail,
                if id == 9 { TEXT } else { INK },
            );
            if id == 10 {
                self.fill(x, y, 1, 1, MINT)
            }
            return;
        }
        let (outer, inner): (&[u16], &[u16]) = match id {
            4 => (
                &[
                    64, 224, 496, 1016, 2044, 4094, 8191, 4094, 2044, 1016, 496, 224, 64,
                ],
                &[16, 56, 108, 198, 387, 198, 108, 56, 16],
            ),
            5 => (
                &[
                    496, 1016, 2044, 4094, 8191, 8191, 8191, 8191, 8191, 4094, 2044, 1016, 496,
                ],
                &[124, 254, 511, 511, 511, 511, 511, 254, 124],
            ),
            _ => (
                &[
                    64, 224, 480, 488, 1020, 2044, 4094, 4094, 4094, 2044, 1016, 496,
                ],
                &[16, 48, 52, 126, 255, 255, 126, 60],
            ),
        };
        self.icon(x, y, outer, INK);
        self.icon(x, y, inner, if hot { TEXT } else { GOLD });
        match id {
            4 => self.fill(x - 1, y - 1, 3, 3, MINT),
            5 => {
                self.fill(x - 2, y - 3, 3, 1, TEXT);
                self.fill(x - 3, y - 2, 1, 2, TEXT)
            }
            _ => self.icon(x, y + 2, &[2, 6, 15, 6], MINT),
        }
    }
    pub(super) unsafe fn samples(&self, id: usize, x: i32, y: i32) {
        let old = THEME.with(|t| t.replace(id));
        self.fill(x, y - 8, 89, 17, BG);
        self.icon(
            x + 12,
            y,
            sprite(id, Play, false)
                .as_deref()
                .unwrap_or(&[64, 112, 124, 127, 124, 112, 64]),
            GOLD,
        );
        if id > 0 {
            self.handle(id, x + 33, y, false);
        }
        for (i, color) in [EDGE, MINT, GOLD].iter().enumerate() {
            self.fill(x + 41 + i as i32 * 15, y - 5, 12, 10, *color)
        }
        THEME.with(|t| t.set(old));
    }
}

#[test]
fn new_themes_cover_all_transport_states() {
    PACK.with_borrow_mut(|p| {
        *p =
            Some(serde_json::from_slice(include_bytes!("../../components/themes-v1.json")).unwrap())
    });
    let mut shapes = std::collections::HashSet::new();
    for id in 1..NAMES.len() {
        for action in [Play, Stop, Next, Prev, Mute, List, Sub, Full, More] {
            for state in [false, true] {
                let mask = sprite(id, action, state).unwrap();
                assert!(mask.len() <= 14 && mask.iter().any(|v| *v != 0));
                assert!(mask.iter().all(|v| *v < 0x4000));
            }
        }
        assert!(shapes.insert(sprite(id, Play, false).unwrap()));
        for cmd in [Play, Mute, Full] {
            assert_ne!(sprite(id, cmd, false), sprite(id, cmd, true))
        }
    }
}

#[derive(serde::Deserialize)]
struct Pack {
    palettes: std::collections::HashMap<String, [u32; 9]>,
    icons: std::collections::HashMap<String, Vec<u16>>,
}
thread_local! {static PACK:std::cell::RefCell<Option<Pack>>=const{std::cell::RefCell::new(Option::None)};}
pub(crate) fn reload_themes() {
    use crate::components::Kind::Themes;
    let pack = Themes
        .path()
        .and_then(|p| std::fs::read(p.join("themes.json")).ok())
        .and_then(|b| {
            use sha2::{Digest, Sha256};
            if format!("{:x}", Sha256::digest(&b)) != Themes.spec().sha256 {
                return Option::None;
            }
            serde_json::from_slice(&b).ok()
        });
    PACK.with_borrow_mut(|p| *p = pack);
}
pub(crate) fn has_themes() -> bool {
    PACK.with_borrow(|p| p.is_some())
}
pub(super) fn palette(id: usize) -> [u32; 9] {
    PACK.with_borrow(|p| {
        p.as_ref()
            .and_then(|p| p.palettes.get(&id.to_string()).copied())
            .unwrap_or([
                BG, PANEL, EDGE, GOLD, MINT, 0x191c2b, 0x34394f, 0x41465e, 0x12242b,
            ])
    })
}
