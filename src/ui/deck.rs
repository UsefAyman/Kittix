use super::*;
impl Canvas {
    pub(super) unsafe fn deck_key(
        &self,
        a: &mut App,
        r: RECT,
        cmd: Act,
        label: &str,
        icon: &[u16],
        color: u32,
    ) {
        a.hits.push((r, cmd));
        let hot = a.hover == cmd;
        let down = a.pressed == cmd;
        self.bevel(r, hot, down);
        let y = (r.top + r.bottom) / 2 + i32::from(down);
        let color = if hot { GOLD } else { color };
        if !icon.is_empty() {
            self.icon(r.left + 12, y + 1, icon, INK);
            self.icon(r.left + 12, y, icon, color);
        }
        let x = r.left + if icon.is_empty() { 2 } else { 20 };
        self.label(rect(x, y - 9, r.right - x - 2, 18), label, 13, color, true)
    }
    pub(super) unsafe fn deck(&self, a: &mut App, w: i32, y: i32) {
        self.fill(0, y, w, 30, PANEL);
        self.fill(0, y, w, 1, EDGE);
        let rec = a.capture.recording.is_some();
        let loop_label = if a.loop_b.is_some() {
            "Off"
        } else if a.loop_a.is_some() {
            "Set B"
        } else {
            "Set A"
        };
        let mut x = 8;
        for (cmd, label, icon, color, width) in [
            (
                Record,
                if rec { "Stop" } else { "Rec" },
                &[28, 62, 127, 127, 127, 62, 28][..],
                if rec && a.tick % 8 < 4 {
                    TEXT
                } else {
                    0xff796d
                },
                61,
            ),
            (
                UseTool(Tool::Shot),
                "PNG",
                &[56, 511, 455, 443, 443, 455, 511],
                MINT,
                59,
            ),
            (Reverse, "Prev", &[65, 67, 71, 79, 71, 67, 65], TEXT, 61),
            (Step, "Next", &[65, 97, 113, 121, 113, 97, 65], TEXT, 61),
            (
                LoopPoint,
                loop_label,
                &[4, 126, 69, 65, 81, 63, 16],
                GOLD,
                67,
            ),
        ] {
            self.deck_key(a, rect(x, y + 4, width, 22), cmd, label, icon, color);
            x += width + 4;
        }
        let info = if a.capture.stopping {
            "Saving...".into()
        } else if rec {
            format!("REC {}", clock(a.player.time() - a.capture.started))
        } else {
            let t = a.capture.cursor.unwrap_or_else(|| a.player.time()).max(0);
            format!("{}.{:03}", clock(t), t % 1000)
        };
        self.label(
            rect(x + 3, y, w - x - 34, 30),
            &info,
            13,
            if rec { 0xff796d } else { MINT },
            false,
        );
        self.deck_key(a, rect(w - 29, y + 4, 22, 22), Advanced, "x", &[], DIM);
    }
}
