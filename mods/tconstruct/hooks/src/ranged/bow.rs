use super::{ammo, projectile};
use crate::tool_data;
use ex::materials::{self, BowLimb};
use ex::ranged::{self, RangedKind};
use ex::tools::Tool;
use mod_api::*;
use rekkit_hooks::Game;

const HOLD_TICKS: i32 = 72_000;
const DRAW_TICKS: u32 = 20;
const FLIGHT_SPEED: f32 = 3.0;
pub(super) const SPREAD: f32 = 0.0075;

pub(super) struct Bow {
    pub(super) kind: &'static RangedKind,
}

pub(super) fn usable(stack: &ItemStack) -> bool {
    !tool_data::read(stack).is_some_and(|tool| tool.broken)
}

pub(super) fn limb_of(tool: &Tool) -> Option<BowLimb> {
    let material = tool.materials.first().and_then(|id| {
        materials::MATERIALS
            .iter()
            .position(|m| m.id == id.as_str())
    })?;
    materials::BOW_LIMBS
        .iter()
        .find(|limb| usize::from(limb.index) == material)
        .copied()
}

pub(super) fn attack_of(tool: &Tool, base: f32) -> f32 {
    if tool.materials.is_empty() {
        base
    } else {
        tool.attack()
    }
}

pub(super) fn wears(tool: &Tool) -> bool {
    !tool.materials.is_empty()
}

pub(super) fn unit(game: &mut Game<'_>) -> f64 {
    game.level
        .with_random(&mut *game.host, |random| random.next_double())
        .unwrap_or(0.5)
}

pub fn zoom(host: &dyn ClientHost) -> Option<Zoom> {
    let in_use = host.local_item_use()?;
    let held = host.local_held_stack(in_use.hand)?;
    let id = held.item().id(host).to_string();
    let kind = ranged::kind(id.strip_prefix("tconstruct:")?)?;
    (kind.zoom > 1.0).then_some(Zoom {
        factor: kind.zoom,
        smooth: true,
        turn: 1.0,
    })
}

#[mod_api::horizon_part]
impl ItemPart for Bow {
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
        if !ranged::can_release(progress, self.kind.minimum_draw) {
            return;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let Some(one) = ammo::peek(&mut game, ammo_kind) else {
            return;
        };
        let Some(saved) = game.engine(&one).and_then(|s| s.to_nbt(&*game.host)) else {
            return;
        };
        let Some(sight) = game.sight() else {
            return;
        };
        let top = limb.map_or(FLIGHT_SPEED, |limb| limb.max_speed);
        let speed = ranged::launch_speed(top, progress) as f64;
        let wobble = f64::from(ranged::accuracy(self.kind.accuracy, progress) * SPREAD) * speed;
        let mut vel = sight[1].map(|c| c * speed);
        for axis in &mut vel {
            *axis += (unit(&mut game) * 2.0 - 1.0) * wobble;
        }
        let base = self.kind.base_attack as f32;
        let total = attack_of(&tool, base);
        let damage = ranged::damage(progress, base, total, true, 1.0);
        let flight = projectile::Flight {
            critical: progress >= 1.0,
            burning: tool.level("blaze") > 0,
            ..projectile::arrow_flight(&saved, Some(player), damage)
        };
        if projectile::launch(game.host, game.level, sight[0], vel, flight).is_none() {
            log::warn!("tconstruct: a bow shot could not be launched");
            return;
        }
        if game.is_creative() {
            return;
        }
        ammo::take(&mut game, ammo_kind);
        let unbreaking = tool.level("unbreaking");
        let costs = ranged::costs_durability(unbreaking, &mut |n| {
            ((unit(&mut game) * f64::from(n)) as u32).min(n.saturating_sub(1))
        });
        if !costs {
            return;
        }
        if wears(&tool) {
            tool.damage += 1;
            if tool.damage >= tool.durability() {
                tool.broken = true;
            }
        }
        let mut held_stack = event.stack.clone();
        tool_data::write(&mut held_stack, &tool);
        let stack = game.stack(&held_stack);
        game.set_held(&stack);
    }
}

pub fn register(r: &mut dyn Registrar) {
    for id in ["shortbow", "longbow"] {
        let Some(kind) = ranged::kind(id) else {
            continue;
        };
        let key = r.item_key(&format!("tconstruct:{id}"));
        r.item_part(key, Bow { kind });
    }
}
