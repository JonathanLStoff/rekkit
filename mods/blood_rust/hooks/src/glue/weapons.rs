use blood_rust::spell::bazooka;
use blood_rust::spell::blaster;
use blood_rust::spell::impact::simple_shot::Shot;
use blood_rust::spell::paradigm::Caster;
use blood_rust::spell::simple::Throw;
use blood_rust::world::{Act, Owner};
use mod_api::*;
use rekkit_hooks::{Game, bridge};

use super::{acts, network, projectile};

const BLASTER: &str = "blood_rust:energy_blaster";
const BAZOOKA: &str = "blood_rust:energy_bazooka";
const ACTIVE: &str = "isActive";
const STAMP: &str = "worldTimeDelay";
const READY: &str = "bmReady";

struct Weapon {
    id: &'static str,
    cost: i32,
    delay: i64,
    upkeep: i32,
    upkeep_ticks: i64,
}

const WEAPONS: [Weapon; 2] = [
    Weapon {
        id: BLASTER,
        cost: blaster::COST,
        delay: blaster::DELAY,
        upkeep: blaster::UPKEEP,
        upkeep_ticks: blaster::UPKEEP_TICKS,
    },
    Weapon {
        id: BAZOOKA,
        cost: bazooka::COST,
        delay: bazooka::DELAY,
        upkeep: bazooka::UPKEEP,
        upkeep_ticks: bazooka::UPKEEP_TICKS,
    },
];

struct Gun(&'static Weapon);

fn armed(data: &std::collections::HashMap<String, String>) -> bool {
    data.get(ACTIVE).is_some_and(|v| v == "true" || v == "1")
}

#[mod_api::horizon_part]
impl ItemPart for Gun {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || game.item_id(event.stack.item()) != self.0.id {
            return None;
        }
        let mut stack = event.stack.clone();
        if !network::bind(&mut stack, self.0.id, Owner(event.player), &name, true) {
            return None;
        }
        let owner = network::owner_of(&stack)?.owner;
        let now = game.game_time();
        let mut data = bridge::custom_data(&stack);
        let active = armed(&data);
        let ready = data.get(READY).and_then(|v| v.parse::<i64>().ok());
        if game.is_sneaking() {
            data.insert(ACTIVE.into(), (!active).to_string());
            let stamp = (now - 1).rem_euclid(self.0.upkeep_ticks);
            data.insert(STAMP.into(), stamp.to_string());
        } else {
            if !active || ready.is_some_and(|at| now < at) {
                return None;
            }
            if !game.is_creative() && !network::charge(&mut game, owner, self.0.cost) {
                return None;
            }
            data.insert(READY.into(), (now + self.0.delay).to_string());
        }
        bridge::set_custom_data(&mut stack, &data, None);
        let held = game.stack(&stack);
        game.set_held(&held);
        if !game.is_sneaking() {
            shoot(&mut game, event.player, self.0.id);
        }
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        if game.item_id(event.stack.item()) != self.0.id {
            return;
        }
        let mut data = bridge::custom_data(event.stack);
        if !armed(&data) {
            return;
        }
        let stamp = data.get(STAMP).and_then(|v| v.parse::<i64>().ok());
        if Some(game.game_time() % self.0.upkeep_ticks) != stamp {
            return;
        }
        let Some(owner) = network::owner_of(event.stack).map(|b| b.owner) else {
            return;
        };
        let mut game = game.with_player(holder, None);
        if game.is_creative() || network::charge(&mut game, owner, self.0.upkeep) {
            return;
        }
        data.insert(ACTIVE.into(), "false".into());
        let mut stack = event.stack.clone();
        bridge::set_custom_data(&mut stack, &data, None);
        let held = game.stack(&stack);
        if let Ok(slot) = usize::try_from(event.slot) {
            game.set_slot(slot, Some(&held));
        }
    }
}

fn chance(game: &mut Game<'_>) -> f32 {
    const STEPS: u32 = 1 << 24;
    acts::roll(game, STEPS) as f32 / STEPS as f32
}

fn shoot(game: &mut Game<'_>, player: u128, weapon: &str) {
    let (Some(at), Some([_, look])) = (game.feet(), game.sight()) else {
        return;
    };
    let Some(who) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let caster = Caster {
        body: who.id(),
        at,
        look,
    };
    let pitch = 0.4 / (chance(game) * 0.4 + 0.8);
    game.play_sound("minecraft:entity.arrow.shoot", at, 0.5, pitch);
    let heavy = weapon == BAZOOKA;
    let shot = if heavy {
        Shot::BazookaMain
    } else {
        Shot::EnergyBlast {
            damage: blaster::DAMAGE,
        }
    };
    projectile::throw(
        &mut *game.host,
        game.level,
        Throw::ahead(shot),
        &caster,
        blaster::SPEED,
        1.0,
    );
    if heavy {
        let pitch = 2.6 + (chance(game) - chance(game)) * 0.8;
        game.play_sound("minecraft:block.fire.extinguish", at, 0.5, pitch);
        let body = who.id();
        let recoil = vec![
            Act::SetMotion {
                body,
                motion: look.map(|v| -v * bazooka::RECOIL),
            },
            Act::SetFall {
                body,
                distance: 0.0,
            },
        ];
        let left = acts::carry_out(&mut *game.host, game.level, recoil);
        if !left.is_empty() {
            log::error!("{BAZOOKA}: the recoil was not carried out");
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for weapon in &WEAPONS {
        let key = r.item_key(weapon.id);
        r.item_part(key, Gun(weapon));
    }
}
