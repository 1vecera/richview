//! Advances for the preset's regular body and UI faces, including horizontal kerning.

use std::ops::Range;

const DATA: &[u8] = include_bytes!("../assets/figure-metrics.bin");

pub(crate) struct FaceMetrics {
    family: &'static str,
    advances: Range<usize>,
    kerning: usize,
    right_classes: usize,
}

include!("../assets/figure-metrics.rs");

impl FaceMetrics {
    pub(crate) fn for_stack(stack: &str) -> Option<&'static Self> {
        let family = stack.split(',').next()?.trim().trim_matches(['\'', '"']);
        FACES.iter().find(|face| face.family == family)
    }

    pub(crate) fn width(&self, text: &str, size: f64) -> f64 {
        let glyphs = DATA[self.advances.clone()].as_chunks::<10>().0;
        let mut previous = 0;
        let mut advance = 0.0;
        for ch in text.chars() {
            let record = glyphs.binary_search_by_key(&(ch as u32), |record| {
                u32::from_le_bytes([record[0], record[1], record[2], record[3]])
            });
            let Ok(index) = record else {
                advance += if ch.is_whitespace() { 3000.0 } else { 6000.0 };
                previous = 0;
                continue;
            };
            // Each record stores the scalar, width, and left and right kerning classes.
            let [_, _, _, _, a, b, l, m, r, s] = glyphs[index];
            let right = usize::from(u16::from_le_bytes([r, s]));
            let pair = self.kerning + 2 * (previous * self.right_classes + right);
            advance += f64::from(u16::from_le_bytes([a, b]))
                + f64::from(i16::from_le_bytes([DATA[pair], DATA[pair + 1]]));
            previous = usize::from(u16::from_le_bytes([l, m]));
        }
        advance * size / 10_000.0
    }
}
