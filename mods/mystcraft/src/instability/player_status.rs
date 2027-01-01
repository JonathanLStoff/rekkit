use crate::age::spec::Potion;

use super::{Action, Chunk, EntityEffect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Blindness,
    Confusion,
    Regeneration,
    Fatigue,
    Hunger,
    Poison,
    Slowness,
    Weakness,
    JumpBoost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Players,
    Mobs,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub status: Status,
    pub duration: i32,
    pub amplifier: i32,
    pub require_sky: bool,
    pub audience: Audience,
}

fn spec(
    status: Status,
    duration: i32,
    amplifier: i32,
    require_sky: bool,
    audience: Audience,
) -> Spec {
    Spec {
        status,
        duration,
        amplifier,
        require_sky,
        audience,
    }
}

pub fn for_provider(id: &str, level: i32) -> Option<Spec> {
    let amplifier = (level - 1).max(0);
    Some(match id {
        "blindness" => spec(Status::Blindness, 200, 0, false, Audience::Both),
        "confusion" => spec(Status::Confusion, 200, 0, false, Audience::Both),
        "enemy_regeneration" => spec(
            Status::Regeneration,
            50 + 25 * amplifier,
            amplifier,
            true,
            Audience::Mobs,
        ),
        "fatigue" => spec(Status::Fatigue, 200, level + 1, false, Audience::Players),
        "hunger" => spec(Status::Hunger, 50, level + 1, true, Audience::Players),
        "poison" => spec(Status::Poison, 200, amplifier, true, Audience::Players),
        "slow" => spec(Status::Slowness, 200, level, true, Audience::Players),
        "weakness" => spec(Status::Weakness, 200, amplifier, true, Audience::Players),
        _ => return None,
    })
}

pub fn for_potion(potion: &Potion, level: i32) -> Option<Spec> {
    let id = match potion {
        Potion::Weakness => "weakness",
        Potion::Poison => "poison",
        Potion::Slowness => "slow",
        Potion::MiningFatigue => "fatigue",
        Potion::Hunger => "hunger",
        Potion::JumpBoost => {
            return Some(spec(Status::JumpBoost, 200, 2, true, Audience::Players));
        }
    };
    for_provider(id, level)
}

pub fn tick(spec: &Spec, chunk: &Chunk, out: &mut Vec<Action>) {
    if chunk.active {
        out.push(Action::OnRandomEntity {
            effect: EntityEffect::Apply {
                status: spec.status,
                duration: spec.duration,
                amplifier: spec.amplifier,
                audience: spec.audience,
            },
            require_sky: spec.require_sky,
            origin: chunk.origin,
        });
    }
}
