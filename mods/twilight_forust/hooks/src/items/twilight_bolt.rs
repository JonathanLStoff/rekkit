use super::ID;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;

pub const WAND: &str = "twilight_forust:scepter_twilight";
pub const WORM: &str = "twilight_forust:moonworm";
pub const ARROW: &str = "minecraft:arrow";
const SNOWBALL: &str = "minecraft:snowball";
const MAGIC: &str = "minecraft:magic";
const AIR: &str = "minecraft:air";
const DAMAGE: f32 = 6.0;
const SPEED: f32 = 1.6;
const PERIOD: i32 = 6;
const USE_TICKS: i32 = 72000;

pub static BOLT: AttachmentType<bool> = AttachmentType {
    namespace: ID,
    name: "twilight_bolt",
    default: || false,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub static SHOT: AttachmentType<bool> = AttachmentType {
    namespace: ID,
    name: "moonworm",
    default: || false,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub struct Scepter;

#[mod_api::horizon_part]
impl ItemPart for Scepter {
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
    if game.main_hand().is_none_or(|s| s.item != WAND) {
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
    let Some(stack) = game.engine(&Stack {
        item: SNOWBALL.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return;
    };
    let Ok(kind) = Identifier::parse(SNOWBALL) else {
        return;
    };
    let Some(shot) = game.host.spawn_projectile_from_rotation(
        LivingRef::new(entity),
        &kind,
        &stack,
        0.0,
        SPEED,
        0.0,
    ) else {
        return;
    };
    let _ = BOLT.set(&mut *game.host, Holder::Entity(shot.entity().id()), true);
    game.damage_held(1);
}

pub fn impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    let projectile = Holder::Entity(event.projectile);
    if BOLT.get_existing(host, projectile).ok().flatten() == Some(true) {
        if let Some(victim) = event.entity.and_then(|id| host.entity(id)) {
            let _ = victim.hurt(host, MAGIC, DAMAGE, None, None);
        }
        return;
    }
    if SHOT.get_existing(host, projectile).ok().flatten() != Some(true) {
        return;
    }
    if event.entity.is_some() {
        event.cancelled = true;
        return;
    }
    let target = [0, 1, 2].map(|i| event.block[i] + event.face[i]);
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(target) == AIR {
        game.set_block(target, WORM);
    }
}
