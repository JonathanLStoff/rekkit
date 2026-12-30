//! What both elevators share (`BlockElevator`, `ItemElevator`): their sixteen colours, and how a dye
//! chooses one.

/// A colour by the number the original keeps in an elevator's metadata and in its item's damage, now the item's kind
/// (`ColorMeta.vanillaBlockId`): white is 0, black 15.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Colour(u8);

/// Each colour as block states and dye tags name it, and its tint.
const COLOURS: [(&str, u32); 16] = [
    ("white", 0x00F0_F0F0),
    ("orange", 0x00EB_8844),
    ("magenta", 0x00C3_54CD),
    ("light_blue", 0x0066_89D3),
    ("yellow", 0x00DE_CF2A),
    ("lime", 0x0041_CD34),
    ("pink", 0x00D8_8198),
    ("gray", 0x0043_4343),
    ("light_gray", 0x00AB_ABAB),
    ("cyan", 0x0028_7697),
    ("purple", 0x007B_2FBE),
    ("blue", 0x0025_3192),
    ("brown", 0x0051_301A),
    ("green", 0x003B_511A),
    ("red", 0x00B3_312C),
    ("black", 0x001E_1B1B),
];

impl Colour {
    pub const WHITE: Self = Self(0);
    pub const BLACK: Self = Self(15);

    pub fn all() -> impl Iterator<Item = Self> {
        (0..16).map(Self)
    }

    /// The colour of an item of this kind (`base::kind`). More than 15 starts again from white.
    pub fn of_kind(kind: u32) -> Self {
        Self((kind & 15) as u8)
    }

    pub fn kind(self) -> u32 {
        self.0.into()
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::all().find(|colour| colour.name() == name)
    }

    pub fn name(self) -> &'static str {
        COLOURS[usize::from(self.0)].0
    }

    /// 0xRRGGBB.
    pub fn rgb(self) -> u32 {
        COLOURS[usize::from(self.0)].1
    }

    /// The item tag of its dyes, the original's ore name `dyeWhite`.
    pub fn dyes(self) -> String {
        format!("c:dyes/{}", self.name())
    }
}

/// The colour a click with an item gives that is a dye of all of `colours`: one of them, as `draw`
/// (a random number below its argument) has it. None for an item that is no dye.
pub fn dyed(colours: &[Colour], draw: impl FnOnce(usize) -> usize) -> Option<Colour> {
    match colours {
        [] => None,
        [only] => Some(*only),
        several => several.get(draw(several.len())).copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_are_numbered_from_white_to_black() {
        assert_eq!(Colour::of_kind(0), Colour::WHITE);
        assert_eq!(Colour::of_kind(15), Colour::BLACK);
        assert_eq!(Colour::of_kind(14).name(), "red");
        assert_eq!(Colour::of_kind(16), Colour::WHITE);
        assert_eq!(Colour::WHITE.name(), "white");
        assert_eq!(Colour::BLACK.name(), "black");
    }

    #[test]
    fn every_colour_is_found_by_its_name() {
        for colour in Colour::all() {
            assert_eq!(Colour::named(colour.name()), Some(colour));
            assert_eq!(Colour::of_kind(colour.kind()), colour);
        }
        assert_eq!(Colour::named("silver"), None);
    }

    #[test]
    fn tints_are_the_originals() {
        assert_eq!(Colour::WHITE.rgb(), 15_790_320);
        assert_eq!(Colour::BLACK.rgb(), 1_973_019);
        let tint = |name| Colour::named(name).map(Colour::rgb);
        assert_eq!(tint("red"), Some(11_743_532));
        assert_eq!(tint("blue"), Some(2_437_522));
        assert_eq!(tint("light_gray"), Some(11_250_603));
        assert_eq!(tint("orange"), Some(15_435_844));
    }

    #[test]
    fn a_dye_gives_its_colour_and_other_items_none() {
        let [red, blue] = ["red", "blue"].map(|name| Colour::named(name).unwrap());
        assert_eq!(red.dyes(), "c:dyes/red");
        assert_eq!(dyed(&[], |_| 0), None);
        assert_eq!(dyed(&[red], |_| unreachable!()), Some(red));
        assert_eq!(dyed(&[red, blue], |_| 1), Some(blue));
    }
}
