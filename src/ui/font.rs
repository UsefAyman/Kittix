use super::*;
pub(crate) use crate::glyph::glyph;
impl Canvas {
    pub(super) unsafe fn bitmap(&self, x: i32, y: i32, text: &str, z: i32, color: u32) {
        for (n, ch) in text.chars().enumerate() {
            if ch == 'p' {
                self.fill(x + n as i32 * 6 * z, y + 7 * z, z, 2 * z, color);
            }
            for (j, row) in glyph(ch).iter().enumerate() {
                for i in 0..5 {
                    if row & (16 >> i) != 0 {
                        self.fill(x + (n as i32 * 6 + i) * z, y + j as i32 * z, z, z, color)
                    }
                }
            }
        }
    }
}
