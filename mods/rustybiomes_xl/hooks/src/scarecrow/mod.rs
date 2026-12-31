pub mod entity;
pub mod model;

use mod_api::*;
use rekkit_hooks::Game;

pub const ID: &str = "rustybiomes_xl:scarecrow";
const FENCES: [&str; 2] = ["minecraft:oak_fence", "minecraft:nether_brick_fence"];
const DROPS: [(&str, u32); 3] = [
    ("minecraft:stick", 3),
    ("minecraft:melon", 1),
    ("minecraft:pumpkin", 1),
];

struct Placed;

#[mod_api::horizon_part]
impl ItemPart for Placed {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        place(host, event).map(|()| InteractionResult::Consume)
    }
}

pub fn register(r: &mut dyn Registrar) {
    entity::register(r);
    let item = r.item_key(ID);
    r.item_part(item, Placed);
}

pub fn fence_offset(block: &str) -> f64 {
    if FENCES.contains(&block) { 0.5 } else { 0.0 }
}

fn place(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<()> {
    let player = host.player(event.player)?;
    if player.may_build(host) != Some(true) || player.may_interact(host, event.pos) != Some(true) {
        return None;
    }
    let level = player.entity().level(host)?;
    let offset = fence_offset(&Game::at(host, level).native_block(event.pos));
    let foot = foot_of(event.pos, event.face, offset);
    let yaw = random_yaw(host, level)?;
    spawn(host, level, foot, yaw)?;
    consume(host, player, event)
}

fn foot_of(pos: [i32; 3], face: [i32; 3], offset: f64) -> [f64; 3] {
    let at: [f64; 3] = std::array::from_fn(|i| f64::from(pos[i] + face[i]));
    [at[0] + 0.5, at[1] + offset, at[2] + 0.5]
}

fn random_yaw(host: &mut dyn ServerHost, level: LevelRef) -> Option<f32> {
    level.with_random(host, |random| random.next_float() * 360.0)
}

fn spawn(host: &mut dyn ServerHost, level: LevelRef, foot: [f64; 3], yaw: f32) -> Option<()> {
    let mut spawn = EntitySpawn::new(SpawnBody::Living {
        reason: SpawnReason::SpawnItemUse,
    });
    spawn.rotation = Some([yaw, 0.0]);
    let entity = level.spawn_entity(host, ID, foot, &spawn)?;
    if let Some(mob) = host.mob(entity) {
        mob.set_persistence_required(host);
    }
    Some(())
}

fn consume(host: &mut dyn ServerHost, player: PlayerRef, event: &UseOnEvent<'_>) -> Option<()> {
    if player.is_creative(host) == Some(true) {
        return Some(());
    }
    let slot = match event.hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    LivingRef::new(player.entity())
        .set_equipment(host, slot, event.stack.clone().shrink(1))
        .ok()
        .map(|_| ())
}

pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
    if event.kind != ID {
        return Flow::Continue;
    }
    let Some(entity) = host.entity(event.entity) else {
        return Flow::Continue;
    };
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return Flow::Continue;
    };
    event.drops.clear();
    if event.player.is_some() {
        drop_stack(host, level, at, ID, 1);
    } else {
        for (id, count) in DROPS {
            drop_stack(host, level, at, id, count);
        }
    }
    Flow::Continue
}

fn drop_stack(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], id: &str, count: u32) {
    let Some(key) = Identifier::parse(id)
        .ok()
        .and_then(|name| host.item_key(&name))
    else {
        return;
    };
    let Some(stack) = ItemStack::new(key, count) else {
        return;
    };
    level.spawn_item(host, at[0], at[1], at[2], stack, 10).ok();
}
