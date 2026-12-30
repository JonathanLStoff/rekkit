//! How an imaginary block appears and goes (`TileEntityImaginaryRenderer`). The original steps once a
//! frame; here the way is that of 60 frames a second, at any frame rate.

const FRAMES: f32 = 60.0;

/// The part of the block that shows after `seconds` more, by the setting `fadingSpeed`.
pub fn step(shown: f32, visible: bool, seconds: f32, speed: f32) -> f32 {
    let way = (seconds.max(0.0) * FRAMES * speed.max(0.0)).min(1.0);
    let to = if visible { shown + way } else { shown - way };
    to.clamp(0.0, 1.0)
}

/// Colour and `shown` as `0xAARRGGBB`; white for the pencil.
pub fn argb(colour: Option<i32>, shown: f32) -> u32 {
    let rgb = colour.map_or(0xFF_FFFF, |colour| colour as u32 & 0xFF_FFFF);
    ((255.0 * shown) as u32) << 24 | rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEED: f32 = 0.0075;

    fn after(mut shown: f32, visible: bool, seconds: f32, frames: u32) -> f32 {
        for _ in 0..frames {
            shown = step(shown, visible, seconds / frames as f32, SPEED);
        }
        shown
    }

    #[test]
    fn a_second_is_the_same_at_every_frame_rate() {
        for frames in [10, 60, 144, 500] {
            assert!((after(0.0, true, 1.0, frames) - 0.45).abs() < 1e-3);
            assert!((after(1.0, false, 1.0, frames) - 0.55).abs() < 1e-3);
        }
    }

    #[test]
    fn it_ends_whole_or_gone() {
        assert_eq!(after(0.0, true, 3.0, 180), 1.0);
        assert_eq!(after(1.0, false, 3.0, 180), 0.0);
        assert_eq!(step(0.5, true, 1000.0, SPEED), 1.0);
        assert_eq!(step(0.5, false, -1.0, SPEED), 0.5);
    }

    #[test]
    fn colour_and_part() {
        assert_eq!(argb(None, 1.0), 0xFFFF_FFFF);
        assert_eq!(argb(Some(0x12_34_56), 0.5), 0x7F12_3456);
        assert_eq!(argb(Some(-1), 0.0), 0x00FF_FFFF);
    }
}
