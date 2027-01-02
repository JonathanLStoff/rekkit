use crate::flight::{Kind, Shot};
use crate::reload::Gun;
use crate::settings::Settings;
use crate::{Sound, BOW, EXPLODE, FUSE, THUNDER, V3};
use rekkit_core::util::XorShift64;

const BALL: &str = "ferris_weaponry:cannon_ball";
const POWDER: &str = "minecraft:gunpowder";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dispense {
    pub kind: Kind,
    pub also_uses: Option<usize>,
}

impl Dispense {
    pub fn of<'a>(
        id: &str,
        slots: impl IntoIterator<Item = (usize, &'a str)>,
        settings: &Settings,
    ) -> Option<Self> {
        let (kind, partner) = match id {
            "ferris_weaponry:musket_round" => (Kind::Bullet, None),
            "ferris_weaponry:blunderbuss_shot" => (Kind::Pellet, None),
            "ferris_weaponry:crossbow_bolt" => (Kind::Bolt, None),
            "ferris_weaponry:poisonous_dart" => (Kind::Dart, None),
            "ferris_weaponry:javelin" => (Kind::Javelin, None),
            "ferris_weaponry:dynamite" => (Kind::Dynamite, None),
            BALL => (Kind::CannonBall, Some(POWDER)),
            POWDER => (Kind::CannonBall, Some(BALL)),
            _ => return None,
        };
        let owner = if id == POWDER { BALL } else { id };
        if !settings.item_on(owner) {
            return None;
        }
        let also_uses = match partner {
            Some(other) => Some(slots.into_iter().find(|(_, held)| *held == other)?.0),
            None => None,
        };
        Some(Self { kind, also_uses })
    }

    pub fn shots(self, pos: V3, facing: V3, rng: &mut XorShift64) -> Vec<Shot> {
        let Some((speed, spread, up)) = self.kind.dispensed() else {
            return Vec::new();
        };
        let mut dir = facing;
        if dir[1] == 0.0 {
            dir[1] = up;
        }
        let count = if self.kind == Kind::Pellet {
            Gun::Blunderbuss.projectiles()
        } else {
            1
        };
        (0..count)
            .map(|_| Shot::launch(self.kind, false, pos, dir, (speed, spread), rng))
            .collect()
    }

    pub fn sounds(self, rng: &mut XorShift64) -> Vec<Sound> {
        match self.kind {
            Kind::Bullet => Gun::Musket.shot_sounds(rng),
            Kind::Pellet => Gun::Blunderbuss.shot_sounds(rng),
            Kind::Dynamite => vec![Sound::new(FUSE, 1.0, 1.2)],
            Kind::CannonBall => vec![
                Sound::new(EXPLODE, 8.0, 1.0 / (rng.unit() * 0.8 + 0.9)),
                Sound::new(THUNDER, 8.0, 1.0 / (rng.unit() * 0.4 + 0.6)),
            ],
            _ => vec![Sound::new(BOW, 1.0, 1.2)],
        }
    }

    pub fn flame(self) -> bool {
        self.kind == Kind::CannonBall
    }
}
