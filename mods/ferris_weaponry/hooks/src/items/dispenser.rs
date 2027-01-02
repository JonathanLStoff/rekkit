use super::settings::settings;
use crate::entities::cannon::{GUNPOWDER, rng};
use crate::entities::projectile::{self, Flight, Puff, puff};
use ferris_weaponry::V3;
use ferris_weaponry::dispense::Dispense;
use mod_api::*;
use rekkit_hooks::Game;

const AMMUNITION: [&str; 8] = [
    "ferris_weaponry:musket_round",
    "ferris_weaponry:blunderbuss_shot",
    "ferris_weaponry:crossbow_bolt",
    "ferris_weaponry:poisonous_dart",
    "ferris_weaponry:javelin",
    "ferris_weaponry:dynamite",
    "ferris_weaponry:cannon_ball",
    GUNPOWDER,
];
const MOUTH: f64 = 0.6;
const SMOKE: i32 = 2000;
const SILENT: i32 = 0;

struct Ammunition;

#[mod_api::horizon_part]
impl ItemPart for Ammunition {
    fn dispense_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseItemEvent<'_>,
    ) -> Option<Dispensed> {
        fire(host, event)
    }
}

fn fire(host: &mut dyn ServerHost, event: &DispenseItemEvent<'_>) -> Option<Dispensed> {
    let level = host.level(event.dimension)?;
    let slots = Game::at(host, level).stored(event.pos);
    let held: Vec<(usize, String)> = slots
        .iter()
        .enumerate()
        .filter_map(|(slot, stack)| Some((slot, stack.as_ref()?.item().id(host).to_string())))
        .collect();
    let held = held.iter().map(|(slot, id)| (*slot, id.as_str()));
    let id = event.stack.item().id(host).to_string();
    let dispense = Dispense::of(&id, held, &settings())?;

    let facing: V3 = event.facing.normal().map(f64::from);
    let mouth = std::array::from_fn(|i| f64::from(event.pos[i]) + 0.5 + facing[i] * MOUTH);
    let mut rng = rng(host, level);
    let mut flying = Vec::new();
    for shot in dispense.shots(mouth, facing, &mut rng) {
        flying.extend(projectile::spawn(host, level, Flight::new(shot), None));
    }
    if flying.is_empty() {
        return None;
    }
    if let Some(slot) = dispense.also_uses {
        let left = slots[slot].clone().and_then(|stack| stack.shrink(1));
        if !Game::at(host, level).set_item_slot(event.pos, slot as u32, left) {
            for shot in flying {
                projectile::remove(host, shot);
            }
            return None;
        }
    }
    for sound in dispense.sounds(&mut rng) {
        let (volume, pitch) = (sound.volume as f32, sound.pitch as f32);
        level.play_sound(host, sound.event, mouth, SoundSource::Blocks, volume, pitch);
    }
    if dispense.flame() {
        puff(host, level, Puff::Flame, mouth, [0.0; 3]);
    }
    level.level_event(host, SMOKE, event.pos, event.facing as i32);
    Some((event.stack.clone().shrink(1), SILENT))
}

pub fn register(r: &mut dyn Registrar) {
    for id in AMMUNITION {
        let item = r.item_key(id);
        r.item_part(item, Ammunition);
    }
}
