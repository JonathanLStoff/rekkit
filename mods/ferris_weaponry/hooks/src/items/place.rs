use super::allowed;
use crate::entities::cannon::{CANNON, place_cannon};
use crate::entities::dummy::{DUMMY, place_dummy};
use mod_api::*;
use rekkit_hooks::Game;

const REACH: f64 = 5.0;
const SNOW: &str = "minecraft:snow";

struct Placed {
    id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for Placed {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !allowed(self.id) {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let game = Game::new(host)?.with_player(event.player, None);
        if game.answered() {
            return None;
        }
        let [eye, look] = game.sight()?;
        let to = std::array::from_fn(|i| eye[i] + look[i] * REACH);
        let level = game.level;
        let hit = level
            .clip(
                &*game.host,
                eye,
                to,
                ClipBlock::Outline,
                ClipFluid::SourceOnly,
            )
            .filter(|hit| !hit.miss)?;
        let [x, mut y, z] = hit.block;
        if game.native_block(hit.block) != SNOW {
            y += 1;
        }
        let host = game.host;
        let player = host.player(event.player)?;
        if player.may_build(host) != Some(true)
            || player.may_interact(host, hit.block) != Some(true)
        {
            return None;
        }
        let foot = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
        if self.id == CANNON {
            place_cannon(host, level, foot, 0.0)?;
        } else {
            let [yaw, _] = player.entity().rotation(host)?;
            place_dummy(host, level, foot, yaw)?;
        }
        if player.is_creative(host) != Some(true) {
            let slot = match event.hand {
                Hand::Main => EquipmentSlot::MainHand,
                Hand::Off => EquipmentSlot::OffHand,
            };
            LivingRef::new(player.entity())
                .set_equipment(host, slot, event.stack.clone().shrink(1))
                .ok()?;
        }
        Some(InteractionResult::Consume)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for id in [CANNON, DUMMY] {
        let item = r.item_key(id);
        r.item_part(item, Placed { id });
    }
}
