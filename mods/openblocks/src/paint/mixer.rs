use super::colours::Colour;
use super::layers::WHITE;
use crate::decor::donation_station::Part;

pub const PAINT_SLOT: usize = 0;
pub const SLOTS: usize = 6;
pub const TICKS: i32 = 300;
pub const MOST_INK: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Cyan,
    Magenta,
    Yellow,
    Black,
}

impl Ink {
    pub const ALL: [Self; 4] = [Self::Cyan, Self::Magenta, Self::Yellow, Self::Black];

    pub fn slot(self) -> usize {
        self as usize + 2
    }

    pub fn of_slot(slot: usize) -> Option<Self> {
        Self::ALL.into_iter().find(|ink| ink.slot() == slot)
    }

    pub fn dyes(self) -> String {
        let number = match self {
            Self::Cyan => 6,
            Self::Magenta => 13,
            Self::Yellow => 11,
            Self::Black => 0,
        };
        Colour::of_dye(number).dyes()
    }

    pub fn saved_as(self) -> &'static str {
        match self {
            Self::Cyan => "lvlCyan",
            Self::Magenta => "lvlMagenta",
            Self::Yellow => "lvlYellow",
            Self::Black => "lvlBlack",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Can(u32),
    Milk,
}

pub fn needs(rgb: u32) -> [f32; 4] {
    let part = |shift: u32| 1.0 - ((rgb >> shift) & 255) as f32 / 255.0;
    let colours = [part(16), part(8), part(0)];
    let black = colours.into_iter().fold(1.0, f32::min);
    if black >= 1.0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let [cyan, magenta, yellow] = colours.map(|part| (part - black) / (1.0 - black));
    [cyan, magenta, yellow, black]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mixer {
    pub colour: u32,
    pub can_colour: u32,
    pub progress: i32,
    pub working: bool,
    pub has_paint: bool,
    pub levels: [f32; 4],
    pub told: i32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            colour: 0xFF_0000,
            can_colour: WHITE,
            progress: 0,
            working: false,
            has_paint: false,
            levels: [0.0; 4],
            told: 0,
        }
    }
}

impl Mixer {
    pub fn checked(mut self) -> Self {
        self.colour &= WHITE;
        self.can_colour &= WHITE;
        self.progress = self.progress.clamp(0, TICKS);
        self.levels = self.levels.map(|level| {
            if level.is_finite() {
                level.clamp(0.0, MOST_INK)
            } else {
                0.0
            }
        });
        self
    }

    pub fn is_shaking(&self) -> bool {
        self.progress > 0
    }

    fn set_colour(&mut self, colour: u32) {
        self.colour = colour & WHITE;
        self.told = self.told.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.working = false;
        self.progress = 0;
    }

    pub fn mix(&mut self, colour: u32) {
        if self.working {
            if colour & WHITE == self.colour {
                return;
            }
            self.reset();
        }
        self.set_colour(colour);
        self.working = true;
    }

    pub fn slots_changed(&mut self, held: Option<Held>) {
        if let Some(Held::Can(colour)) = held {
            if !self.working {
                self.set_colour(colour);
            }
        }
        match held {
            Some(Held::Can(colour)) => self.can_colour = colour & WHITE,
            Some(Held::Milk) => self.can_colour = WHITE,
            None => {}
        }
        self.has_paint = held.is_some();
    }

    pub fn tick(
        &mut self,
        mut held: Option<Held>,
        mut take: impl FnMut(Ink) -> bool,
    ) -> Option<u32> {
        let mut made = None;
        if self.working {
            if held.is_none() || !self.has_ink(held, &mut take) {
                self.reset();
            } else if self.progress >= TICKS {
                self.reset();
                let needs = needs(self.colour);
                for (level, part) in self.levels.iter_mut().zip(needs) {
                    *level -= part;
                }
                made = Some(self.colour);
                held = Some(Held::Can(self.colour));
                self.slots_changed(held);
            } else {
                self.progress += 1;
            }
        }
        for ink in Ink::ALL {
            if self.levels[ink as usize] <= 1.0 && take(ink) {
                self.levels[ink as usize] += 1.0;
                self.slots_changed(held);
            }
        }
        made
    }

    fn has_ink(&mut self, held: Option<Held>, take: &mut impl FnMut(Ink) -> bool) -> bool {
        let needs = needs(self.colour);
        for ink in [Ink::Cyan, Ink::Yellow, Ink::Magenta, Ink::Black] {
            if needs[ink as usize] > self.levels[ink as usize] {
                if !take(ink) {
                    return false;
                }
                self.levels[ink as usize] += 1.0;
                self.slots_changed(held);
            }
        }
        true
    }

    pub fn seen_colour(&self) -> u32 {
        if !self.is_shaking() {
            return self.can_colour;
        }
        let amount = f64::from(self.progress) / f64::from(TICKS);
        let mix = |shift: u32| {
            let of = |colour: u32| f64::from((colour >> shift) & 255);
            let mixed = of(self.can_colour) * (1.0 - amount) + of(self.colour) * amount;
            (mixed as u32 & 255) << shift
        };
        mix(16) | mix(8) | mix(0)
    }
}

pub fn mark(slots: impl IntoIterator<Item = String>) -> i32 {
    let mut hash = 0x811C_9DC5_u32;
    for slot in slots {
        for byte in slot.bytes().chain([0]) {
            hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    }
    hash as i32
}

const fn part(
    at: [f32; 3],
    size: [f32; 3],
    offset: [f32; 2],
    pivot: [f32; 3],
    turn: [f32; 3],
) -> Part {
    Part {
        at,
        size,
        offset,
        pivot,
        turn,
    }
}

pub const TEXTURE: f32 = 64.0;

#[rustfmt::skip]
pub const MODEL: [Part; 7] = [
    part([-5.0, 0.0, -5.0], [10.0, 4.0, 1.0], [22.0, 20.0], [0.0, 2.0, 0.0], [-0.292_884_8, 0.0, 0.0]),
    part([-6.0, 0.0, -6.0], [1.0, 16.0, 12.0], [0.0, 36.0], [0.0; 3], [0.0, std::f32::consts::PI, 0.0]),
    part([-6.0, 0.0, -6.0], [1.0, 16.0, 12.0], [0.0, 36.0], [0.0; 3], [0.0; 3]),
    part([-5.0, 0.0, 5.0], [10.0, 16.0, 1.0], [0.0, 19.0], [0.0; 3], [0.0; 3]),
    part([-5.0, 0.0, -10.0], [10.0, 1.0, 10.0], [22.0, 25.0], [0.0, 0.0, 5.0], [0.111_535_8, 0.0, 0.0]),
    part([-5.0, 14.0, -7.0], [10.0, 1.0, 12.0], [0.0, 0.0], [0.0; 3], [0.0; 3]),
    part([-5.0, 10.0, -6.0], [10.0, 4.0, 1.0], [26.0, 36.0], [0.0; 3], [0.0; 3]),
];

pub type CanSide = (&'static str, bool, [[f32; 3]; 4], [f32; 4]);

pub fn can() -> [CanSide; 6] {
    let ([x1, y1, z1], [x2, y2, z2]) = ([4.0, 0.0, 4.0], [11.2, 11.0, 12.0]);
    let side = |sprite, painted, corners: [[f32; 3]; 4], uv| {
        let corners = corners.map(|corner| corner.map(|v: f32| v / 16.0 - 0.5));
        (sprite, painted, corners, uv)
    };
    let [top, foot] = [16.0 - y2, 16.0 - y1];
    [
        side(
            "openblocks:block/paintcan_bottom",
            false,
            [[x1, y1, z2], [x1, y1, z1], [x2, y1, z1], [x2, y1, z2]],
            [x1, 16.0 - z2, x2, 16.0 - z1],
        ),
        side(
            "openblocks:block/paintcan_top",
            true,
            [[x1, y2, z1], [x1, y2, z2], [x2, y2, z2], [x2, y2, z1]],
            [x1, z1, x2, z2],
        ),
        side(
            "openblocks:block/paintcan_side",
            false,
            [[x2, y2, z1], [x2, y1, z1], [x1, y1, z1], [x1, y2, z1]],
            [16.0 - x2, top, 16.0 - x1, foot],
        ),
        side(
            "openblocks:block/paintcan_front",
            false,
            [[x1, y2, z2], [x1, y1, z2], [x2, y1, z2], [x2, y2, z2]],
            [x1, top, x2, foot],
        ),
        side(
            "openblocks:block/paintcan_left",
            false,
            [[x1, y2, z1], [x1, y1, z1], [x1, y1, z2], [x1, y2, z2]],
            [z1, top, z2, foot],
        ),
        side(
            "openblocks:block/paintcan_right",
            false,
            [[x2, y2, z2], [x2, y1, z2], [x2, y1, z1], [x2, y2, z1]],
            [16.0 - z2, top, 16.0 - z1, foot],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: u32 = 0xFF_0000;
    const GREEN: u32 = 0x00_FF00;

    fn tick(mixer: &mut Mixer, held: Option<Held>, dyes: &mut [u32; 4]) -> Option<u32> {
        mixer.tick(held, |ink| {
            let dye = &mut dyes[ink as usize];
            let is_there = *dye > 0;
            *dye -= u32::from(is_there);
            is_there
        })
    }

    #[test]
    fn each_colour_needs_its_inks() {
        assert_eq!(needs(RED), [0.0, 1.0, 1.0, 0.0]);
        assert_eq!(needs(GREEN), [1.0, 0.0, 1.0, 0.0]);
        assert_eq!(needs(0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(needs(WHITE), [0.0; 4]);
        assert_eq!(needs(0x80_8080)[..3], [0.0; 3]);
    }

    #[test]
    fn dyes_become_ink_one_a_tick_up_to_two() {
        let mut mixer = Mixer::default();
        let mut dyes = [3, 1, 0, 0];
        tick(&mut mixer, None, &mut dyes);
        assert_eq!((mixer.levels, dyes), ([1.0, 1.0, 0.0, 0.0], [2, 0, 0, 0]));
        tick(&mut mixer, None, &mut dyes);
        tick(&mut mixer, None, &mut dyes);
        assert_eq!((mixer.levels[0], dyes[0]), (2.0, 1));
    }

    #[test]
    fn a_mix_is_done_on_the_301st_tick() {
        let green = Some(Held::Can(GREEN));
        let mut mixer = Mixer {
            levels: [0.0, 1.0, 1.5, 0.0],
            ..Mixer::default()
        };
        mixer.slots_changed(green);
        mixer.mix(RED);
        for passed in 1..=TICKS {
            assert_eq!(tick(&mut mixer, green, &mut [0; 4]), None);
            assert_eq!((mixer.progress, mixer.can_colour), (passed, GREEN));
        }
        assert_eq!(tick(&mut mixer, green, &mut [0; 4]), Some(RED));
        assert_eq!(mixer.levels, [0.0, 0.0, 0.5, 0.0]);
        assert_eq!((mixer.can_colour, mixer.progress), (RED, 0));
        assert!(!mixer.working);
    }

    #[test]
    fn without_a_can_or_a_dye_the_mix_stops_and_the_ink_stays() {
        let mut mixer = Mixer::default();
        mixer.mix(RED);
        mixer.progress = 100;
        tick(&mut mixer, None, &mut [0, 5, 5, 0]);
        assert_eq!((mixer.working, mixer.progress), (false, 0));

        let mut mixer = Mixer::default();
        mixer.mix(RED);
        tick(&mut mixer, Some(Held::Milk), &mut [0, 0, 1, 0]);
        assert!(!mixer.working);
        assert_eq!(mixer.levels, [0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn the_colour_follows_the_can_only_while_idle() {
        let mut mixer = Mixer::default();
        mixer.slots_changed(Some(Held::Can(GREEN)));
        assert_eq!((mixer.colour, mixer.can_colour), (GREEN, GREEN));
        mixer.slots_changed(Some(Held::Milk));
        assert_eq!((mixer.colour, mixer.can_colour), (GREEN, WHITE));
        mixer.mix(RED);
        mixer.slots_changed(Some(Held::Can(GREEN)));
        assert_eq!((mixer.colour, mixer.can_colour), (RED, GREEN));
        mixer.slots_changed(None);
        assert_eq!((mixer.can_colour, mixer.has_paint), (GREEN, false));
    }

    #[test]
    fn the_same_colour_again_does_not_start_anew() {
        let mut mixer = Mixer::default();
        mixer.mix(RED);
        mixer.progress = 50;
        mixer.mix(RED);
        assert_eq!(mixer.progress, 50);
        mixer.mix(GREEN);
        assert_eq!((mixer.progress, mixer.working), (0, true));
    }

    #[test]
    fn the_paint_fades_from_the_old_colour_to_the_new() {
        let mut mixer = Mixer {
            colour: 0x00_00FF,
            can_colour: RED,
            ..Mixer::default()
        };
        assert_eq!(mixer.seen_colour(), RED);
        mixer.progress = 150;
        assert_eq!(mixer.seen_colour(), 0x7F_007F);
        mixer.progress = 300;
        assert_eq!(mixer.seen_colour(), 0x00_00FF);
    }

    #[test]
    fn broken_values_are_mended() {
        let mixer = Mixer {
            colour: u32::MAX,
            progress: -5,
            levels: [f32::NAN, -1.0, 9.0, 1.5],
            ..Mixer::default()
        };
        let mixer = mixer.checked();
        assert_eq!((mixer.colour, mixer.progress), (WHITE, 0));
        assert_eq!(mixer.levels, [0.0, 0.0, 2.0, 1.5]);
    }

    #[test]
    fn other_slots_have_another_mark() {
        let of = |slots: &[&str]| mark(slots.iter().map(|&slot| slot.to_owned()));
        assert_eq!(of(&["a", "b"]), of(&["a", "b"]));
        assert_ne!(of(&["a", "b"]), of(&["ab"]));
        assert_ne!(of(&[]), of(&[""]));
    }

    #[test]
    fn the_inks_are_in_their_slots() {
        let slots = Ink::ALL.map(Ink::slot);
        assert_eq!(slots, [2, 3, 4, 5]);
        assert_eq!(Ink::of_slot(1), None);
        assert_eq!(Ink::of_slot(3), Some(Ink::Magenta));
        let tags = Ink::ALL.map(Ink::dyes);
        assert_eq!(
            tags,
            [
                "c:dyes/cyan",
                "c:dyes/magenta",
                "c:dyes/yellow",
                "c:dyes/black"
            ]
        );
    }
}
