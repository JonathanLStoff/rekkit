#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(u8);

const COLOURS: [(&str, u32); 16] = [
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

const TOLERANCE: i32 = 16;

impl Colour {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..16).map(Self)
    }

    pub fn of_dye(number: u8) -> Self {
        Self(number & 15)
    }

    pub fn of_block(number: u8) -> Self {
        Self(!number & 15)
    }

    pub fn nearest(rgb: u32) -> Option<Self> {
        let far = |colour: &Self| distance(colour.rgb(), rgb);
        Self::all()
            .min_by_key(far)
            .filter(|found| far(found) < 3 * TOLERANCE * TOLERANCE)
    }

    pub fn dye_number(self) -> u8 {
        self.0
    }

    pub fn block_number(self) -> u8 {
        !self.0 & 15
    }

    pub fn rgb(self) -> u32 {
        COLOURS[usize::from(self.0)].1
    }

    pub fn name(self) -> &'static str {
        COLOURS[usize::from(self.0)].0
    }

    pub fn dyes(self) -> String {
        format!("c:dyes/{}", self.name())
    }
}

fn distance(one: u32, other: u32) -> i32 {
    let part = |rgb: u32, by: u32| (rgb >> by & 0xFF) as i32;
    [16, 8, 0]
        .into_iter()
        .map(|by| (part(one, by) - part(other, by)).pow(2))
        .sum()
}

pub fn hex(rgb: u32) -> String {
    format!("#{rgb:06X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_run_from_black_and_a_blocks_from_white() {
        let ends = [0, 1, 14, 15].map(Colour::of_dye);
        assert_eq!(ends.map(Colour::name), ["black", "red", "orange", "white"]);
        assert_eq!(ends.map(Colour::block_number), [15, 14, 1, 0]);
        assert_eq!(ends[0].rgb(), 0x1E_1B1B);
        assert_eq!(ends[3].rgb(), 0xF0_F0F0);
        assert_eq!(Colour::of_dye(16), ends[0]);
        for colour in Colour::all() {
            assert_eq!(Colour::of_dye(colour.dye_number()), colour);
            assert_eq!(Colour::of_block(colour.block_number()), colour);
        }
        assert_eq!(Colour::of_dye(7).dyes(), "c:dyes/light_gray");
    }

    #[test]
    fn a_colour_is_its_own_nearest() {
        for colour in Colour::all() {
            assert_eq!(Colour::nearest(colour.rgb()), Some(colour));
        }
    }

    #[test]
    fn nothing_is_near_from_a_squared_distance_of_768_on() {
        let black = Colour::of_dye(0).rgb();
        assert_eq!(Colour::nearest(black - 0x0F_1700), Some(Colour::of_dye(0)));
        assert_eq!(Colour::nearest(black - 0x10_1010), None);
        for loud in [0x00_00FF, 0x00_FF00, 0xFF_0000] {
            assert_eq!(Colour::nearest(loud), None);
        }
    }

    #[test]
    fn a_tooltip_shows_six_digits() {
        assert_eq!(hex(255), "#0000FF");
        assert_eq!(hex(0xFF_FFFF), "#FFFFFF");
    }
}
