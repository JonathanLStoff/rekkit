use mod_api::*;
use rekkit_hooks::Game;

pub const ITEM: &str = "twilight_forust:scepter_life_draining";
const USE_TICKS: i32 = 72000;
const PERIOD: i32 = 5;
const REACH: f64 = 20.0;
const DAMAGE: f32 = 6.0;
const HEAL: f32 = 6.0;
const FULL_FOOD: i32 = 20;
const SLOW: &str = "minecraft:slowness";
const SLOW_TICKS: i32 = 20;
const SLOW_LEVEL: i32 = 2;
const MAGIC: &str = "minecraft:magic";

pub struct LifeDrain;

#[mod_api::horizon_part]
impl ItemPart for LifeDrain {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        super::hold(host, event)
    }
}

pub fn tick(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, None);
    if game.main_hand().is_none_or(|s| s.item != ITEM) {
        return;
    }
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(left) = living.item_use_remaining(&*game.host) else {
        return;
    };
    let used = USE_TICKS - left;
    if left <= 0 || left >= USE_TICKS || used % PERIOD != 0 {
        return;
    }
    let Some(target) = aim(&game, entity) else {
        return;
    };
    if target.hurt(&mut *game.host, MAGIC, DAMAGE, None, None) != Some(true) {
        return;
    }
    game.damage_held(1);
    if let (Some(slow), Some(victim)) = (game.host.effect_key(SLOW), game.host.living(target)) {
        victim.add_effect(
            &mut *game.host,
            &ActiveEffect::new(slow, SLOW_TICKS, SLOW_LEVEL, false, true, true),
        );
    }
    if let Some(living) = game.host.living(entity) {
        living.heal(&mut *game.host, HEAL);
    }
    if let Some(holder) = game.host.player(player) {
        holder.set_food_level(&mut *game.host, FULL_FOOD);
    }
}

fn aim(game: &Game, me: EntityRef) -> Option<EntityRef> {
    let [eye, view] = game.sight()?;
    let end = [
        eye[0] + view[0] * REACH,
        eye[1] + view[1] * REACH,
        eye[2] + view[2] * REACH,
    ];
    let min = [0, 1, 2].map(|i| eye[i].min(end[i]) - 1.0);
    let max = [0, 1, 2].map(|i| eye[i].max(end[i]) + 1.0);
    let mut best: Option<(f64, EntityRef)> = None;
    for candidate in game
        .level
        .entities_in(&*game.host, min, max)
        .into_iter()
        .flatten()
    {
        let Some(at) = candidate.position(&*game.host) else {
            continue;
        };
        let centre = [at[0], at[1] + 0.9, at[2]];
        let along = ((centre[0] - eye[0]) * view[0]
            + (centre[1] - eye[1]) * view[1]
            + (centre[2] - eye[2]) * view[2])
            .clamp(0.0, REACH);
        let point = [
            eye[0] + view[0] * along,
            eye[1] + view[1] * along,
            eye[2] + view[2] * along,
        ];
        let gap = (0..3)
            .map(|i| (centre[i] - point[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        if gap < 1.0 && candidate != me && best.as_ref().is_none_or(|(d, _)| along < *d) {
            best = Some((along, candidate));
        }
    }
    best.map(|(_, entity)| entity)
}
