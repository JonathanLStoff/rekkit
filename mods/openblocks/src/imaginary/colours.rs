//! The sixteen colours crayons and their glasses are made in (`ColorUtils.ColorMeta`). A crayon's
//! colour is any `0xRRGGBB`: mixing makes others.

/// Name of the dye and colour, in the original's order.
pub const COLOURS: [(&str, i32); 16] = [
    ("black", 1_973_019),
    ("red", 11_743_532),
    ("green", 3_887_386),
    ("brown", 5_320_730),
    ("blue", 2_437_522),
    ("purple", 8_073_150),
    ("cyan", 2_651_799),
    ("light_gray", 11_250_603),
    ("gray", 4_408_131),
    ("pink", 14_188_952),
    ("lime", 4_312_372),
    ("yellow", 14_602_026),
    ("light_blue", 6_719_955),
    ("magenta", 12_801_229),
    ("orange", 15_435_844),
    ("white", 15_790_320),
];

/// The three channels, red first.
pub fn channels(colour: i32) -> [i32; 3] {
    [16, 8, 0].map(|shift| colour >> shift & 0xFF)
}

pub fn from_channels([red, green, blue]: [i32; 3]) -> i32 {
    red << 16 | green << 8 | blue
}

/// `openblocks.misc.color`: `%06X`.
pub fn hex(colour: i32) -> String {
    format!("{colour:06X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixteen_different_colours() {
        let mut colours = COLOURS.map(|(_, colour)| colour);
        colours.sort_unstable();
        assert!(colours.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(colours
            .iter()
            .all(|colour| (0..=0xFF_FFFF).contains(colour)));
    }

    #[test]
    fn channels_come_back() {
        for (_, colour) in COLOURS {
            assert_eq!(from_channels(channels(colour)), colour);
        }
        assert_eq!(channels(0x12_34_56), [0x12, 0x34, 0x56]);
    }

    #[test]
    fn written_in_six_digits() {
        assert_eq!(hex(0xFF), "0000FF");
        assert_eq!(hex(11_743_532), "B3312C");
    }
}
