use super::*;

// Amber plastic case and smoked glass on a 48 by 34 pixel grid.
impl Canvas {
    pub(super) unsafe fn idle(&self, a: &mut App, w: i32, h: i32) {
        let (cx, cy) = (w / 2, h / 2);
        if a.panel.open() {
            return;
        }
        if a.editor.open && a.queue.is_empty() {
            if let Some(clip) = a.editor.seq.clips.get(a.editor.seq.selected) {
                self.tape(cx - 15, cy - 26, a.editor.seq.selected, true);
                self.label(
                    rect(20, cy - 7, w - 40, 20),
                    &title(&clip.path),
                    14,
                    TEXT,
                    true,
                );
                self.label(
                    rect(20, cy + 12, w - 40, 18),
                    "Space to preview",
                    13,
                    MINT,
                    true,
                );
            } else {
                self.label(
                    rect(10, cy - 12, w - 20, 24),
                    "Add a clip or drop one on the timeline",
                    13,
                    MINT,
                    true,
                );
            }
            return;
        }
        if !a.queue.is_empty() {
            self.tape(cx - 15, cy - 39, a.index, a.active);
            if a.active {
                for n in 0..13 {
                    let bar = if a.player.state() == 4 {
                        2
                    } else {
                        3 + ((n * 17 + a.tick as i32 / 2) % 11)
                    };
                    self.fill(
                        cx - 31 + 5 * n,
                        cy + 35 - bar,
                        3,
                        bar,
                        if n % 3 == 0 { GOLD } else { MINT },
                    )
                }
            }
            self.label(
                rect(24, cy - 13, w - 48, 26),
                &title(&a.queue[a.index]),
                15,
                DIM,
                true,
            );
            return;
        }
        let hot = a.hover == Open;
        let pressed = a.pressed == Open;
        let scale = if h < 290 || w < 540 { 2 } else { 3 };
        let y = cy - 17 * scale - 26;
        let x = cx - 24 * scale;
        let step = a.tick;
        let pixel =
            |i, j, b, d, c| self.fill(x + i * scale, y + j * scale, b * scale, d * scale, c);
        let cream = 0xffe7ad;
        let orange = 0xe68a50;
        let rust = 0x995046;
        let shade = 0x502f38;
        // Soft contact shadow. The cord curls up like a tail.
        pixel(5, 32, 39, 1, 0x20212e);
        pixel(10, 33, 28, 1, 0x171924);
        for (i, j, b, d) in [
            (37, 28, 7, 2),
            (43, 26, 3, 3),
            (45, 23, 2, 4),
            (44, 21, 2, 3),
            (42, 20, 3, 2),
        ] {
            pixel(i, j, b, d, rust);
            pixel(i, j, b, 1, orange);
        }
        pixel(42, 20, 2, 1, cream);
        for i in [10, 33] {
            pixel(i, 29, 5, 3, rust);
            pixel(i, 31, 4, 1, orange);
        }
        // Ears
        for side in [false, true] {
            for row in 0..7 {
                let i = if side { 37 - row } else { 9 };
                pixel(i, 1 + row, row + 2, 1, if side { orange } else { GOLD });
                pixel(i, 1 + row, 1, 1, cream);
                if row > 2 {
                    pixel(i + 2, 1 + row, row - 2, 1, 0xb6534a);
                }
            }
        }
        for (i, j, b, d, c) in [
            (8, 6, 32, 24, shade),
            (6, 8, 36, 20, rust),
            (7, 7, 34, 22, orange),
            (8, 6, 31, 1, cream),
            (7, 7, 32, 20, GOLD),
            (6, 9, 1, 16, cream),
            (8, 7, 28, 1, 0xffda8b),
            (8, 27, 31, 1, orange),
            (9, 29, 30, 1, rust),
            (9, 10, 24, 14, rust),
            (10, 9, 22, 16, rust),
            (11, 8, 20, 1, orange),
            (11, 25, 20, 1, cream),
            (10, 24, 22, 1, cream),
            (32, 11, 1, 12, cream),
            (10, 11, 22, 12, INK),
            (11, 10, 20, 14, INK),
            (12, 11, 18, 12, 0x193337),
            (11, 12, 20, 10, 0x193337),
            (12, 11, 18, 1, 0x285055),
            (35, 10, 3, 4, rust),
            (34, 11, 5, 2, rust),
            (35, 10, 3, 3, cream),
            (36, 10, 1, 2, orange),
            (35, 16, 3, 1, shade),
            (35, 18, 3, 1, shade),
            (35, 20, 3, 1, shade),
            (35, 23, 3, 1, rust),
            (35, 23, 2, 1, MINT),
        ] {
            pixel(i, j, b, d, c)
        }
        for j in (13..22).step_by(2) {
            pixel(12, j, 18, 1, 0x1b3c40);
        }
        pixel(12, 12, 3, 1, 0x507270);
        pixel(12, 13, 1, 1, 0x507270);
        // Match the small enamel badge to the theme's transport silhouette.
        let theme = a.settings.library.theme;
        if theme > 0 {
            let shape: &[u8] = match theme {
                1 => &[3, 7, 6],
                2 => &[5, 7, 2],
                3 => &[7, 0, 7],
                4 => &[2, 7, 2],
                5 => &[2, 5, 2],
                6 => &[2, 6, 7],
                7 => &[6, 9, 6],
                8 => &[5, 2, 2],
                9 => &[2, 5, 5],
                _ => &[4, 2, 1],
            };
            for (row, mask) in shape.iter().enumerate() {
                for j in 0..4 {
                    if mask & (8 >> j) != 0 {
                        pixel(19 + j, 4 + row as i32, 1, 1, MINT)
                    }
                }
            }
        }
        let look = if step % 96 > 81 {
            -1
        } else if step % 96 > 64 {
            1
        } else {
            0
        };
        if step % 96 > 74 && !hot {
            pixel(46, 20, 1, 3, GOLD);
            pixel(45, 19, 2, 1, cream);
        }
        for i in [15, 25] {
            if hot {
                pixel(i, 16, 1, 1, MINT);
                pixel(i + 1, 15, 2, 1, MINT);
                pixel(i + 3, 16, 1, 1, MINT)
            } else if step % 46 < 2 {
                pixel(i, 17, 3, 1, MINT)
            } else {
                pixel(i + look, 15, 2, 4, 0x417d71);
                pixel(i + look, 15, 2, 3, MINT);
                pixel(i + look, 15, 1, 1, 0xe6ffed)
            }
        }
        for i in [13, 27] {
            pixel(i, 19, 2, 1, 0xe88476);
        }
        pixel(20, 19, 2, 1, MINT);
        pixel(19, 18, 1, 1, MINT);
        pixel(22, 18, 1, 1, MINT);
        for (i, j, phase) in [
            (-5, 14, 0),
            (50, 6, 9),
            (2, 4, 16),
            (54, 18, 25),
            (-1, 25, 32),
        ] {
            let t = (step + phase) % 40;
            let c = if t < 12 {
                GOLD
            } else if t < 24 {
                0x8c765e
            } else {
                0x53546a
            };
            pixel(i, j, 1, 1, c);
            if t < 12 {
                pixel(i - 1, j, 3, 1, c);
                pixel(i, j - 1, 1, 3, c);
                pixel(i, j, 1, 1, cream)
            }
        }
        let ty = y + 37 * scale;
        let prompt = "Drop media here";
        self.bitmap(cx - prompt.len() as i32 * 6, ty, prompt, 2, TEXT);
        let by = ty + 23;
        a.hits.push((rect(cx - 105, y, 210, by + 29 - y), Open));
        let offset = i32::from(pressed);
        let b = by + offset;
        self.bevel(rect(cx - 48, b, 96, 25), hot, pressed);
        self.fill(
            cx - 46,
            b + 2,
            92,
            20,
            if pressed {
                orange
            } else if hot {
                cream
            } else {
                GOLD
            },
        );
        self.fill(cx - 45, b + 2, 90, 1, 0xffefbd);
        self.fill(cx - 45, b + 20, 90, 2, if pressed { rust } else { orange });
        self.icon(
            cx - 30,
            b + 11,
            &[
                0x780, 0x440, 0x41f, 0x401, 0x7ff, 0x7ff, 0x7ff, 0x7ff, 0x7ff,
            ],
            0x432930,
        );
        self.bitmap(cx - 18, b + 8, "Open file", 1, 0x392530);
    }
}
