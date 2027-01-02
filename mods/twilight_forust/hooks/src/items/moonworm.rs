use super::twilight_bolt;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;

pub const QUEEN: &str = "twilight_forust:moonworm_queen";
const MOONWORM: &str = "twilight_forust:moonworm";
const AIR: &str = "minecraft:air";
const SOUND: &str = "minecraft:entity.slime.squish";
const USE_TICKS: i32 = 72000;
const MIN_HOLD: i32 = 12;
const SHOT_COST: i32 = 2;
const PLACE_COST: i32 = 1;
const MAX_DAMAGE: u32 = 256;
const SHOT_SPEED: f32 = 1.6;

pub struct Queen;

#[mod_api::horizon_part]
impl ItemPart for Queen {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(host)?.with_player(event.player, Some(event.stack));
        (game.stack(event.stack).item == QUEEN).then_some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        place(host, event)
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, Some(event.stack));
        if game.stack(event.stack).item != QUEEN
            || USE_TICKS - event.time_left <= MIN_HOLD
            || game.stack(event.stack).damage + 1 >= MAX_DAMAGE
        {
            return;
        }
        shoot(&mut game, player, event);
    }
}

fn place(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    if game.stack(event.stack).item != QUEEN || game.stack(event.stack).damage + 1 >= MAX_DAMAGE {
        return None;
    }
    let target = [0, 1, 2].map(|i| event.pos[i] + event.face[i]);
    if game.native_block(target) != AIR {
        return None;
    }
    game.set_block(target, MOONWORM);
    game.play_sound(SOUND, target.map(f64::from), 1.0, 1.0);
    game.damage_held(PLACE_COST);
    Some(InteractionResult::Success)
}

fn shoot(game: &mut Game<'_>, player: u128, event: &mut ReleaseUsingEvent<'_>) {
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(stack) = game.engine(&Stack {
        item: twilight_bolt::ARROW.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return;
    };
    let Ok(kind) = Identifier::parse(twilight_bolt::ARROW) else {
        return;
    };
    let Some(shot) = game.host.spawn_projectile_from_rotation(
        LivingRef::new(entity),
        &kind,
        &stack,
        0.0,
        SHOT_SPEED,
        0.0,
    ) else {
        return;
    };
    let _ = twilight_bolt::SHOT.set(&mut *game.host, Holder::Entity(shot.entity().id()), true);
    game.damage_held(SHOT_COST);
    event.used = true;
}
