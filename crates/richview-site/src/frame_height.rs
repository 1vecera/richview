//! What a message from the report in the playground's frame may ask the frame's height to be. The
//! report is untrusted markup in an opaque frame (the runtime's `preview_fit` sends its height), so
//! the page takes a number only: finite, at least a pixel, and no more than [`MAX`].

/// The key of the message the report sends, and of the number in it.
pub const KEY: &str = "richview-preview-height";

/// The most a frame is made, in pixels. A report taller than this scrolls inside it.
pub const MAX: f64 = 40_000.0;

/// The height the frame takes for an asked-for `height`: `None` for anything that is not a plain number the
/// frame can be, and `MAX` for one that is more than it may be.
pub fn taken(height: f64) -> Option<f64> {
    (height.is_finite() && height >= 1.0).then(|| height.min(MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_takes_a_plain_bounded_number_and_nothing_else() {
        assert_eq!(taken(640.0), Some(640.0));
        assert_eq!(taken(1.0), Some(1.0));
        assert_eq!(taken(MAX), Some(MAX));
        assert_eq!(taken(1.0e9), Some(MAX), "a longer ask is held to the most");
        for refused in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.0,
            0.5,
            -1.0,
            -1.0e9,
        ] {
            assert_eq!(taken(refused), None, "{refused}");
        }
    }
}
