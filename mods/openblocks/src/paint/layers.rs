pub const MOST: usize = 127;

pub const WHITE: u32 = 0xFF_FFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stencil {
    CreeperFace,
    Border,
    Stripes,
    Corner,
    Corner2,
    Corner3,
    Hole,
    Spiral,
    ThickStripes,
    Splat,
    Storage,
    Heart,
    Heart2,
    Music,
    Balloon,
}

impl Stencil {
    pub const ALL: [Self; 15] = [
        Self::CreeperFace,
        Self::Border,
        Self::Stripes,
        Self::Corner,
        Self::Corner2,
        Self::Corner3,
        Self::Hole,
        Self::Spiral,
        Self::ThickStripes,
        Self::Splat,
        Self::Storage,
        Self::Heart,
        Self::Heart2,
        Self::Music,
        Self::Balloon,
    ];

    pub fn of_number(number: u32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    pub fn number(self) -> u32 {
        self as u32
    }

    pub fn saved_name(self) -> &'static str {
        match self {
            Self::CreeperFace => "CREEPER_FACE",
            Self::Border => "BORDER",
            Self::Stripes => "STRIPES",
            Self::Corner => "CORNER",
            Self::Corner2 => "CORNER2",
            Self::Corner3 => "CORNER3",
            Self::Hole => "HOLE",
            Self::Spiral => "SPIRAL",
            Self::ThickStripes => "THICKSTRIPES",
            Self::Splat => "SPLAT",
            Self::Storage => "STORAGE",
            Self::Heart => "HEART",
            Self::Heart2 => "HEART2",
            Self::Music => "MUSIC",
            Self::Balloon => "BALLOON",
        }
    }

    pub fn saved_as(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.saved_name() == name)
    }

    pub fn paint_sprite(self) -> &'static str {
        match self {
            Self::CreeperFace => "openblocks:block/stencil_creeperface",
            Self::Border => "openblocks:block/stencil_border",
            Self::Stripes => "openblocks:block/stencil_stripes",
            Self::Corner => "openblocks:block/stencil_corner",
            Self::Corner2 => "openblocks:block/stencil_corner2",
            Self::Corner3 => "openblocks:block/stencil_corner3",
            Self::Hole => "openblocks:block/stencil_hole",
            Self::Spiral => "openblocks:block/stencil_spiral",
            Self::ThickStripes => "openblocks:block/stencil_thickstripes",
            Self::Splat => "openblocks:block/stencil_splat",
            Self::Storage => "openblocks:block/stencil_storage",
            Self::Heart => "openblocks:block/stencil_heart",
            Self::Heart2 => "openblocks:block/stencil_heart2",
            Self::Music => "openblocks:block/stencil_music",
            Self::Balloon => "openblocks:block/stencil_balloon",
        }
    }

    pub fn cover_sprite(self) -> &'static str {
        match self {
            Self::CreeperFace => "openblocks:block/stencilcover_creeperface",
            Self::Border => "openblocks:block/stencilcover_border",
            Self::Stripes => "openblocks:block/stencilcover_stripes",
            Self::Corner => "openblocks:block/stencilcover_corner",
            Self::Corner2 => "openblocks:block/stencilcover_corner2",
            Self::Corner3 => "openblocks:block/stencilcover_corner3",
            Self::Hole => "openblocks:block/stencilcover_hole",
            Self::Spiral => "openblocks:block/stencilcover_spiral",
            Self::ThickStripes => "openblocks:block/stencilcover_thickstripes",
            Self::Splat => "openblocks:block/stencilcover_splat",
            Self::Storage => "openblocks:block/stencilcover_storage",
            Self::Heart => "openblocks:block/stencilcover_heart",
            Self::Heart2 => "openblocks:block/stencilcover_heart2",
            Self::Music => "openblocks:block/stencilcover_music",
            Self::Balloon => "openblocks:block/stencilcover_balloon",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub colour: u32,
    rotation: u8,
    pub stencil: Option<Stencil>,
    pub cover: bool,
}

impl Layer {
    pub fn new(colour: u32, rotation: u8, stencil: Option<Stencil>, cover: bool) -> Self {
        Self {
            colour: colour & WHITE,
            rotation: rotation & 3,
            stencil,
            cover,
        }
    }

    fn cover_of(stencil: Stencil, rotation: u8) -> Self {
        Self::new(0, rotation, Some(stencil), true)
    }

    pub fn rotation(&self) -> u8 {
        self.rotation
    }

    pub fn seen_colour(&self) -> u32 {
        if self.cover {
            WHITE
        } else {
            self.colour
        }
    }

    pub fn sprite(&self) -> Option<&'static str> {
        let stencil = self.stencil?;
        Some(if self.cover {
            stencil.cover_sprite()
        } else {
            stencil.paint_sprite()
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layers(Vec<Layer>);

impl Layers {
    pub fn load(saved: impl IntoIterator<Item = Layer>) -> Self {
        Self(saved.into_iter().take(MOST).collect())
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Layer> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn cover(&self) -> Option<Stencil> {
        self.0.last().filter(|top| top.cover)?.stencil
    }

    pub fn paint_through(&mut self, colour: u32) -> bool {
        let Some(stencil) = self.cover() else {
            return false;
        };
        let full = self.0.len() >= MOST;
        let Some(top) = self.0.last_mut().filter(|_| !full) else {
            return false;
        };
        top.colour = colour & WHITE;
        top.cover = false;
        let rotation = top.rotation;
        self.0.push(Layer::cover_of(stencil, rotation));
        true
    }

    pub fn lay(&mut self, stencil: Stencil) -> Laid {
        let full = self.0.len() >= MOST;
        match (self.cover(), self.0.last_mut()) {
            (Some(old), _) if old == stencil => Laid::Refused,
            (Some(old), Some(top)) => {
                top.stencil = Some(stencil);
                Laid::Instead(old)
            }
            _ if full => Laid::Refused,
            _ => {
                self.0.push(Layer::cover_of(stencil, 0));
                Laid::New
            }
        }
    }

    pub fn remove_cover(&mut self) -> Option<Stencil> {
        let stencil = self.cover()?;
        self.0.pop();
        Some(stencil)
    }

    pub fn rotate_cover(&mut self) -> bool {
        let covered = self.cover().is_some();
        match self.0.last_mut().filter(|_| covered) {
            Some(top) => {
                top.rotation = (top.rotation + 1) & 3;
                true
            }
            None => false,
        }
    }

    pub fn clear(&mut self) -> bool {
        let any = !self.0.is_empty();
        self.0.clear();
        any
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(1 + self.0.len() * LAYER);
        bytes.push(self.0.len() as u8);
        for layer in &self.0 {
            bytes.extend(layer.colour.to_be_bytes());
            bytes.push(layer.rotation);
            bytes.push(layer.stencil.map_or(NONE, |stencil| stencil as u8));
            bytes.push(layer.cover.into());
        }
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        let Some((&count, rest)) = bytes.split_first() else {
            return Self::default();
        };
        let layer = |&[a, r, g, b, rotation, stencil, cover]: &[u8; LAYER]| {
            let stencil = Stencil::of_number(stencil.into());
            let colour = u32::from_be_bytes([a, r, g, b]);
            Layer::new(colour, rotation, stencil, cover != 0)
        };
        let layers = rest.as_chunks().0.iter().map(layer);
        Self::load(layers.take(count.into()))
    }
}

const LAYER: usize = 7;
const NONE: u8 = 0xFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laid {
    Refused,
    New,
    Instead(Stencil),
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: u32 = 0xFF_0000;
    const BLUE: u32 = 0x00_00FF;

    fn covered(stencil: Stencil) -> Layers {
        let mut side = Layers::default();
        assert_eq!(side.lay(stencil), Laid::New);
        side
    }

    #[test]
    fn stencils_keep_their_numbers_and_saved_names() {
        assert_eq!(Stencil::of_number(0), Some(Stencil::CreeperFace));
        assert_eq!(Stencil::of_number(14), Some(Stencil::Balloon));
        assert_eq!(Stencil::of_number(15), None);
        assert_eq!(Stencil::of_number(u32::MAX), None);
        for (number, stencil) in (0..).zip(Stencil::ALL) {
            assert_eq!(stencil.number(), number);
            assert_eq!(Stencil::saved_as(stencil.saved_name()), Some(stencil));
        }
        assert_eq!(Stencil::saved_as("NOPE"), None);
        assert_eq!(Stencil::saved_as(""), None);
    }

    #[test]
    fn paint_goes_through_a_stencil_which_then_lies_on_it() {
        let mut side = covered(Stencil::Border);
        assert!(side.rotate_cover());
        assert!(side.paint_through(RED));
        let layers: Vec<_> = side.iter().copied().collect();
        let border = Some(Stencil::Border);
        assert_eq!(layers[0], Layer::new(RED, 1, border, false));
        assert_eq!(layers[1], Layer::new(0, 1, border, true));
        assert_eq!(layers[0].seen_colour(), RED);
        assert_eq!(layers[0].sprite(), Some("openblocks:block/stencil_border"));
        assert_eq!(layers[1].seen_colour(), WHITE);
        let cover = "openblocks:block/stencilcover_border";
        assert_eq!(layers[1].sprite(), Some(cover));
    }

    #[test]
    fn without_a_stencil_nothing_is_painted_through() {
        let mut side = Layers::default();
        assert!(!side.paint_through(RED));
        let mut side = covered(Stencil::Hole);
        side.paint_through(RED);
        assert_eq!(side.remove_cover(), Some(Stencil::Hole));
        let before = side.clone();
        assert!(!side.paint_through(BLUE));
        assert!(!side.rotate_cover());
        assert_eq!(side.remove_cover(), None);
        assert_eq!(side, before);
        assert_eq!(side.len(), 1);
    }

    #[test]
    fn another_stencil_takes_the_place_and_the_turn_of_the_first() {
        let mut side = covered(Stencil::Border);
        side.rotate_cover();
        assert_eq!(side.lay(Stencil::Border), Laid::Refused);
        assert_eq!(side.lay(Stencil::Heart), Laid::Instead(Stencil::Border));
        assert_eq!(side.len(), 1);
        assert_eq!(side.cover(), Some(Stencil::Heart));
        assert_eq!(side.iter().next().map(Layer::rotation), Some(1));
    }

    #[test]
    fn a_stencil_turns_back_to_the_start_after_four_clicks() {
        let mut side = covered(Stencil::Music);
        let turns = [(); 4].map(|()| {
            side.rotate_cover();
            side.iter().last().map(Layer::rotation)
        });
        assert_eq!(turns, [Some(1), Some(2), Some(3), Some(0)]);
    }

    #[test]
    fn clearing_says_whether_there_was_anything() {
        let mut side = covered(Stencil::Splat);
        assert!(side.clear());
        assert!(side.is_empty());
        assert!(!side.clear());
    }

    #[test]
    fn a_side_holds_127_layers_and_no_more() {
        let mut side = covered(Stencil::Border);
        for _ in 1..MOST {
            assert!(side.paint_through(RED));
        }
        assert_eq!(side.len(), 127);
        let full = side.clone();
        assert!(!side.paint_through(BLUE));
        assert_eq!(side, full);
        assert_eq!(side.lay(Stencil::Hole), Laid::Instead(Stencil::Border));

        let bare = Layer::new(RED, 0, Some(Stencil::Border), false);
        let mut side = Layers::load(vec![bare; 300]);
        assert_eq!(side.len(), 127);
        assert_eq!(side.lay(Stencil::Border), Laid::Refused);
        assert_eq!(side.len(), 127);
    }

    #[test]
    fn layers_arrive_as_they_were_sent() {
        let mut side = covered(Stencil::Balloon);
        side.rotate_cover();
        side.paint_through(BLUE);
        let bytes = side.to_bytes();
        assert_eq!(bytes.len(), 1 + 2 * 7);
        assert_eq!(bytes[..8], [2, 0, 0, 0, 0xFF, 1, 14, 0]);
        assert_eq!(Layers::from_bytes(&bytes), side);
        assert_eq!(Layers::from_bytes(&Layers::default().to_bytes()).len(), 0);
        assert_eq!(Layers::from_bytes(&[]).len(), 0);
        assert_eq!(Layers::from_bytes(&bytes[..10]).len(), 1);
    }

    #[test]
    fn an_unknown_pattern_arrives_as_none() {
        for unknown in [0xFF, 15] {
            let side = Layers::from_bytes(&[1, 0, 0, 0, 9, 7, unknown, 1]);
            let layer = Layer::new(9, 3, None, true);
            assert_eq!(side.iter().copied().collect::<Vec<_>>(), [layer]);
            assert_eq!(side.cover(), None);
            assert_eq!(layer.sprite(), None);
            assert_eq!(Layers::from_bytes(&side.to_bytes()), side);
        }
    }
}
