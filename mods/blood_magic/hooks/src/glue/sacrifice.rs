use blood_magic::altar::sacrifice::{SOUL_FRAY_TICKS, self_sacrifice};
use mod_api::*;
use rekkit_hooks::Game;

use super::acts;
use super::altar;
use super::demon_placer;
use super::incense::{player_incense, set_player_incense};
use super::sigil_holding::set_place;

const KNIFE: &str = "blood_magic:sacrificial_knife";
const DAGGER: &str = "blood_magic:dagger_of_sacrifice";
const CREATIVE_KNIFE: &str = "blood_magic:creative_sacrificial_knife";

const KNIFE_HP: f32 = 2.0;
const KNIFE_LP: i32 = 200;
const SOUL_FRAY_LP: i32 = 20;
const SOUL_FRAY: &str = "blood_magic:soul_fray";

const HOLD_TICKS: i32 = 72000;

const FIZZ: &str = "minecraft:block.fire.extinguish";

const PREPARED: &str = "minecraft:enchantment_glint_override";

const MAGIC: &str = "minecraft:magic";
const KILL_DAMAGE: f32 = 1000.0;

const DEATH_HEALTH: f32 = 0.001;

const BOSSES: [&str; 2] = ["minecraft:ender_dragon", "minecraft:wither"];

const ANIMALS: [&str; 30] = [
    "minecraft:cow",
    "minecraft:mooshroom",
    "minecraft:pig",
    "minecraft:sheep",
    "minecraft:chicken",
    "minecraft:horse",
    "minecraft:skeleton_horse",
    "minecraft:zombie_horse",
    "minecraft:donkey",
    "minecraft:mule",
    "minecraft:llama",
    "minecraft:trader_llama",
    "minecraft:wolf",
    "minecraft:ocelot",
    "minecraft:cat",
    "minecraft:rabbit",
    "minecraft:goat",
    "minecraft:camel",
    "minecraft:fox",
    "minecraft:bee",
    "minecraft:panda",
    "minecraft:polar_bear",
    "minecraft:turtle",
    "minecraft:frog",
    "minecraft:axolotl",
    "minecraft:armadillo",
    "minecraft:sniffer",
    "minecraft:strider",
    "minecraft:hoglin",
    "minecraft:parrot",
];

fn is_child(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(nbt) = entity.nbt(host) else {
        return false;
    };
    let aged = matches!(nbt.get(&"Age".into()), Some(Tag::Int(age)) if *age < 0);
    let baby = matches!(nbt.get(&"IsBaby".into()), Some(Tag::Byte(flag)) if *flag != 0);
    aged || baby
}

fn soul_fray(host: &dyn ServerHost, entity: EntityRef) -> bool {
    let (Some(key), Some(living)) = (host.effect_key(SOUL_FRAY), host.living(entity)) else {
        return false;
    };
    living
        .effects(host)
        .unwrap_or_default()
        .iter()
        .any(|effect| effect.id == key)
}

fn give_soul_fray(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(key) = host.effect_key(SOUL_FRAY) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let effect = ActiveEffect::new(key, SOUL_FRAY_TICKS, 0, false, true, true);
    living.add_effect(host, &effect);
}

fn prepared(stack: &ItemStack) -> bool {
    let patch = stack.components().map(|c| c.as_nbt());
    matches!(patch.and_then(|p| p.get(&PREPARED.into())), Some(Tag::Byte(flag)) if *flag != 0)
}

fn prepare(host: &mut dyn ServerHost, event: &InventoryTickEvent<'_>) {
    let Some(player) = host.acting_player().map(|p| p.uuid()) else {
        return;
    };
    let ready = player_incense(host, player) > 0.0;
    if ready == prepared(event.stack) {
        return;
    }
    let mut knife = event.stack.clone();
    let mut patch = knife
        .components()
        .map(|c| c.as_nbt().clone())
        .unwrap_or_default();
    if ready {
        patch.insert(PREPARED.into(), Tag::Byte(1));
    } else {
        patch.remove(&PREPARED.into());
    }
    if let Err(error) = knife.set_components(patch) {
        log::error!("a sacrificial knife was not prepared: {error:?}");
        return;
    }
    let slot = event.slot;
    set_place(host, &ItemPlace::PlayerSlot { player, slot }, &knife);
}

fn sacrifice_health(game: &mut Game<'_>, player: u128) -> Option<()> {
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    let living = game.host.living(entity)?;
    let (lp, left) = self_sacrifice(
        living.health(&*game.host)?,
        living.max_health(&*game.host)?,
        player_incense(&*game.host, player),
        soul_fray(&*game.host, entity),
    )?;
    let feet = game.feet()?;
    if altar::sacrifice_to_altar(game, feet, lp, false) {
        living.set_health(&mut *game.host, left);
        set_player_incense(&mut *game.host, player, 0.0);
        give_soul_fray(&mut *game.host, entity);
    }
    Some(())
}

struct Knife;

#[mod_api::horizon_part]
impl ItemPart for Knife {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if prepared(event.stack) {
            event.duration = HOLD_TICKS;
        }
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Bow;
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        prepare(host, event);
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        if let Some(game) = Game::new(host) {
            let mut game = game.with_player(player, Some(event.stack));
            sacrifice_health(&mut game, player);
        }
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));

        if game.item_id(event.stack.item()) != KNIFE || prepared(event.stack) {
            return None;
        }
        let player = game
            .level
            .entity_by_uuid(&*game.host, EntityUuid(event.player))?;
        let lp = if soul_fray(&*game.host, player) {
            SOUL_FRAY_LP
        } else {
            KNIFE_LP
        };
        stab(&mut game, event.player, lp)
    }
}

fn stab(game: &mut Game<'_>, player: u128, lp: i32) -> Option<InteractionResult> {
    game.host.player(player)?;
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    let living = game.host.living(entity)?;
    let feet = game.feet()?;

    let mut dying = false;
    if !game.is_creative() {
        let left = living.health(&*game.host)? - KNIFE_HP;
        dying = left <= DEATH_HEALTH;
        if !dying {
            living.set_health(&mut *game.host, left);
        }
    }
    let level = game.level;
    let roll = level.with_random(game.host, |random| {
        random.next_float() - random.next_float()
    });
    let pitch = 2.6 + roll.unwrap_or_default() * 0.8;
    game.play_sound(FIZZ, feet.map(|v| v + 0.5), 0.5, pitch);
    acts::red_dust(game, feet);
    altar::sacrifice_to_altar(game, feet, lp, false);

    if dying {
        entity.hurt(&mut *game.host, MAGIC, KILL_DAMAGE, None, None);
    }
    Some(InteractionResult::Success)
}

struct CreativeKnife;

#[mod_api::horizon_part]
impl ItemPart for CreativeKnife {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != CREATIVE_KNIFE
            || player_incense(&*game.host, event.player) > 0.0
        {
            return None;
        }
        stab(&mut game, event.player, i32::MAX)
    }
}

struct Dagger;

#[mod_api::horizon_part]
impl ItemPart for Dagger {
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };

        if host.player(player).is_none() {
            return;
        }
        let Some(mut game) = Game::new(host).map(|g| g.with_player(player, Some(event.stack)))
        else {
            return;
        };
        if game.item_id(event.stack.item()) != DAGGER {
            return;
        }
        let Some(entity) = game.host.entity(event.entity) else {
            return;
        };
        let Some(living) = game.host.living(entity) else {
            return;
        };
        if living.player(&*game.host).is_some()
            || BOSSES.contains(&event.kind)
            || living.health(&*game.host).unwrap_or(0.0) < 0.5
            || is_child(&mut *game.host, entity)
        {
            return;
        }
        let demon = event.kind.starts_with("blood_magic:");
        if demon && event.kind.contains("grunt") {
            return;
        }
        let lp = match event.kind {
            "minecraft:villager" => 2000,
            "minecraft:slime" | "minecraft:magma_cube" => 150,
            "minecraft:enderman" => 200,
            kind if ANIMALS.contains(&kind) => 250,
            _ => 500,
        };
        let Some(feet) = entity.position(&*game.host) else {
            return;
        };
        if demon {

            demon_placer::forgo_crystal(&mut *game.host, event.entity);
            altar::notify_of_demon(&mut game, feet);
        }
        if altar::sacrifice_to_altar(&mut game, feet, lp, true) {
            let block = feet.map(|v| v.floor() as i32);
            for _ in 0..8 {
                acts::blood_particle(&mut game, block);
            }
            entity.hurt(&mut *game.host, MAGIC, KILL_DAMAGE, None, None);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let knife = r.item_key(KNIFE);
    r.item_part(knife, Knife);
    let dagger = r.item_key(DAGGER);
    r.item_part(dagger, Dagger);
    let creative = r.item_key(CREATIVE_KNIFE);
    r.item_part(creative, CreativeKnife);
}
