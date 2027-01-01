use super::bow::{SPREAD, attack_of, limb_of, unit, usable, wears};
use super::{ammo, projectile};
use crate::tool_data;
use ex::materials::BowLimb;
use ex::ranged::{self, Ammo, RangedKind};
use ex::tools::Tool;
use mod_api::*;
use rekkit_hooks::bridge::{custom_data, remove_custom_data, set_custom_data};
use rekkit_hooks::{Game, Stack};

const HOLD_TICKS: i32 = 72_000;
const DRAW_TICKS: u32 = 40;
const FLIGHT_SPEED: f32 = 3.0;
const PLAYER_SLOTS: usize = 36;
const LOADED_KEY: &str = "tconstruct_loaded";
const LOADED_DATA_KEY: &str = "tconstruct_loaded_data";

pub(super) struct Crossbow {
    pub(super) kind: &'static RangedKind,
}

fn loaded_bolt(stack: &ItemStack) -> Option<(String, Option<String>)> {
    let mut data = custom_data(stack);
    let id = data.remove(LOADED_KEY)?;
    Some((id, data.remove(LOADED_DATA_KEY)))
}

fn set_loaded(stack: &mut ItemStack, bolt: Option<(&str, Option<&str>)>) {
    match bolt {
        Some((id, data)) => {
            let mut entries = custom_data(stack);
            entries.insert(LOADED_KEY.to_owned(), id.to_owned());
            match data {
                Some(text) => {
                    entries.insert(LOADED_DATA_KEY.to_owned(), text.to_owned());
                }
                None => {
                    entries.remove(LOADED_DATA_KEY);
                }
            }
            set_custom_data(stack, &entries, None);
        }
        None => {
            remove_custom_data(stack, LOADED_KEY);
            remove_custom_data(stack, LOADED_DATA_KEY);
        }
    }
}

fn pick_bolt(game: &mut Game<'_>, ammo: Ammo) -> Option<Stack> {
    let id = ammo::item_id(ammo);
    for slot in 0..PLAYER_SLOTS {
        let Some(found) = game.slot(slot) else {
            continue;
        };
        if found.item != id {
            continue;
        }
        let Some(engine) = game.engine(&found) else {
            continue;
        };
        let left = custom_data(&engine)
            .get(ammo::AMOUNT_KEY)
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(found.count);
        if ranged::can_shoot(left) {
            return Some(found);
        }
    }
    None
}

fn bolt_nbt(game: &mut Game<'_>, id: &str, data: Option<&str>) -> Option<Compound> {
    let one = Stack {
        item: id.to_owned(),
        count: 1,
        damage: 0,
        extra: data.map(str::to_owned),
    };
    game.engine(&one).and_then(|s| s.to_nbt(&*game.host))
}

fn shoot(
    game: &mut Game<'_>,
    kind: &RangedKind,
    tool: &Tool,
    limb: Option<BowLimb>,
    bolt: &Compound,
    player: u128,
    progress: f32,
) -> bool {
    let Some(sight) = game.sight() else {
        return false;
    };
    let top = limb.map_or(FLIGHT_SPEED, |limb| limb.max_speed);
    let speed = ranged::launch_speed(top, progress) as f64;
    let wobble = f64::from(ranged::accuracy(kind.accuracy, progress) * SPREAD) * speed;
    let mut vel = sight[1].map(|c| c * speed);
    for axis in &mut vel {
        *axis += (unit(game) * 2.0 - 1.0) * wobble;
    }
    let base = kind.base_attack as f32;
    let damage = ranged::damage(progress, base, attack_of(tool, base), true, 1.0);
    let flight = projectile::Flight {
        critical: progress >= 1.0,
        ..projectile::arrow_flight(bolt, Some(player), damage)
    };
    projectile::launch(game.host, game.level, sight[0], vel, flight).is_some()
}

fn costs_wear(game: &mut Game<'_>, tool: &Tool) -> bool {
    let unbreaking = tool.level("unbreaking");
    ranged::costs_durability(unbreaking, &mut |n| {
        ((unit(&mut *game) * f64::from(n)) as u32).min(n.saturating_sub(1))
    })
}

#[mod_api::horizon_part]
impl ItemPart for Crossbow {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if usable(event.stack) {
            event.duration = HOLD_TICKS;
        }
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        if usable(event.stack) {
            *event.animation = UseAnimation::Bow;
        }
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if !usable(event.stack) {
            return;
        }
        let Some(ammo_kind) = self.kind.ammo else {
            return;
        };
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let mut tool = tool_data::of(event.stack, self.kind.id);
        let limb = limb_of(&tool);
        let draw = limb.map_or(DRAW_TICKS, |limb| limb.draw_speed);
        let held = (HOLD_TICKS - event.time_left).max(0) as u32;
        let progress = ranged::progress(held, ranged::draw_ticks(draw));
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let mut held_stack = event.stack.clone();
        if let Some((id, data)) = loaded_bolt(event.stack) {
            let Some(bolt) = bolt_nbt(&mut game, &id, data.as_deref()) else {
                return;
            };
            if !shoot(&mut game, self.kind, &tool, limb, &bolt, player, 1.0) {
                return;
            }
            set_loaded(&mut held_stack, None);
            if !game.is_creative() && wears(&tool) && costs_wear(&mut game, &tool) {
                tool.damage += 1;
                if tool.damage >= tool.durability() {
                    tool.broken = true;
                }
            }
            tool_data::write(&mut held_stack, &tool);
            let stack = game.stack(&held_stack);
            game.set_held(&stack);
            return;
        }
        if progress < 1.0 {
            return;
        }
        let Some(one) = pick_bolt(&mut game, ammo_kind) else {
            return;
        };
        if bolt_nbt(&mut game, &one.item, one.extra.as_deref()).is_none() {
            return;
        }
        if !game.is_creative() {
            ammo::take(&mut game, ammo_kind);
        }
        set_loaded(
            &mut held_stack,
            Some((one.item.as_str(), one.extra.as_deref())),
        );
        let stack = game.stack(&held_stack);
        game.set_held(&stack);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let Some(kind) = ranged::kind("crossbow") else {
        return;
    };
    let key = r.item_key("tconstruct:crossbow");
    r.item_part(key, Crossbow { kind });
}
