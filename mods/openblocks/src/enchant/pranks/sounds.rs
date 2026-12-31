//! The pranks for ears and eyes: a sound out of nowhere, two potions and mobs nobody sees
//! (`SoundFlimFlam`, `EffectFlimFlam`, `InvisibleMobsFlimFlam`).

/// The volume slider a sound follows, as the original's sound files say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slider {
    Master,
    Blocks,
    Players,
    Hostile,
}

pub const SOUNDS: [(&str, Slider); 12] = [
    ("openblocks:annoying.mosquito", Slider::Master),
    ("openblocks:annoying.alarmclock", Slider::Master),
    ("openblocks:annoying.vibrate", Slider::Master),
    ("openblocks:best.feature.ever.fart", Slider::Players),
    ("minecraft:entity.tnt.primed", Slider::Blocks),
    ("minecraft:entity.generic.explode", Slider::Blocks),
    ("minecraft:entity.item.break", Slider::Players),
    ("minecraft:entity.blaze.ambient", Slider::Hostile),
    ("minecraft:entity.enderman.stare", Slider::Hostile),
    ("minecraft:entity.ghast.warn", Slider::Hostile),
    ("minecraft:entity.zombified_piglin.angry", Slider::Hostile),
    ("minecraft:entity.creeper.hurt", Slider::Hostile),
];

/// An effect with the least and the most of its ticks and of its amplifier.
#[derive(Debug, PartialEq, Eq)]
pub struct Effect {
    pub id: &'static str,
    amplifier: [i32; 2],
    ticks: [i32; 2],
}

const fn effect(id: &'static str, amplifier: [i32; 2], seconds: [i32; 2]) -> Effect {
    Effect {
        id,
        amplifier,
        ticks: [seconds[0] * 20, seconds[1] * 20],
    }
}

pub const EFFECTS: [Effect; 6] = [
    effect("minecraft:blindness", [1, 1], [15, 60]),
    effect("minecraft:nausea", [1, 1], [15, 60]),
    effect("minecraft:mining_fatigue", [50, 100], [15, 60]),
    effect("minecraft:jump_boost", [30, 50], [5, 15]),
    effect("minecraft:speed", [50, 100], [5, 15]),
    effect("minecraft:slowness", [4, 7], [5, 15]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dose {
    pub effect: &'static str,
    pub ticks: i32,
    pub amplifier: i32,
}

/// Two different effects. `below` gives a number from 0 to under the one it is asked for.
pub fn doses(mut below: impl FnMut(i32) -> i32) -> [Dose; 2] {
    let first = below(EFFECTS.len() as i32) as usize;
    let mut second = below(EFFECTS.len() as i32 - 1) as usize;
    if second >= first {
        second += 1;
    }
    [first, second].map(|at| {
        let Effect {
            id,
            amplifier,
            ticks,
        } = &EFFECTS[at];
        let mut one_of = |[least, most]: [i32; 2]| least + below(most - least + 1);
        Dose {
            effect: id,
            ticks: one_of(*ticks),
            amplifier: one_of(*amplifier),
        }
    })
}

/// What a mob gets that vanishes: ten minutes.
pub const VANISHED: Dose = Dose {
    effect: "minecraft:invisibility",
    ticks: 12_000,
    amplifier: 1,
};

/// Whether a mob vanishes; `drawn` is 0 to below 1.
pub fn vanishes(drawn: f32) -> bool {
    f64::from(drawn) < 0.3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_different_effects_in_their_ranges() {
        let mut seen = std::collections::BTreeSet::new();
        for first in 0..6 {
            for second in 0..5 {
                let mut drawn = [first, second].into_iter();
                let [a, b] = doses(|_| drawn.next().unwrap_or(0));
                assert_ne!(a.effect, b.effect);
                seen.insert((a.effect, b.effect));
            }
        }
        assert_eq!(seen.len(), 30);
    }

    #[test]
    fn the_least_and_the_most_of_each() {
        let with = |pick: i32, most: bool| {
            let mut asked = 0;
            doses(|bound| {
                asked += 1;
                match asked {
                    1 => pick,
                    2 => 0,
                    _ if most => bound - 1,
                    _ => 0,
                }
            })[0]
        };
        let least: Vec<_> = (0..6).map(|at| with(at, false)).collect();
        let most: Vec<_> = (0..6).map(|at| with(at, true)).collect();
        assert!(least[..3].iter().all(|dose| dose.ticks == 300));
        assert!(most[..3].iter().all(|dose| dose.ticks == 1200));
        assert!(least[3..].iter().all(|dose| dose.ticks == 100));
        assert!(most[3..].iter().all(|dose| dose.ticks == 300));
        let amplifiers =
            |doses: &[Dose]| doses.iter().map(|dose| dose.amplifier).collect::<Vec<_>>();
        assert_eq!(amplifiers(&least), [1, 1, 50, 30, 50, 4]);
        assert_eq!(amplifiers(&most), [1, 1, 100, 50, 100, 7]);
    }

    #[test]
    fn three_of_ten_mobs_vanish() {
        assert!(vanishes(0.0) && vanishes(0.299));
        assert!(!vanishes(0.301) && !vanishes(0.999));
    }

    #[test]
    fn twelve_different_sounds() {
        let mut names = SOUNDS.map(|(name, _)| name);
        names.sort_unstable();
        assert!(names.windows(2).all(|pair| pair[0] != pair[1]));
    }
}
