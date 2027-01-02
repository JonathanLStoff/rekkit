use super::ID;
use mod_api::*;
use rekkit_hooks::Game;

pub const WAND: &str = "twilight_forust:zombie_scepter";
const REACH: f64 = 20.0;
const STEP: f64 = 0.5;
const LOYAL_ZOMBIE: &str = "twilight_forust:loyal_zombie";
const AIR: &str = "minecraft:air";
const STRENGTH: &str = "minecraft:strength";
const LIFETIME: i32 = 1200;
const USE_TICKS: i32 = 31;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Summon {
    pub owner: u128,
    pub ticks: i32,
}

pub static OWNED: AttachmentType<Summon> = AttachmentType {
    namespace: ID,
    name: "zombie_owner",
    default: Summon::default,
    codec: Some(AttachmentCodec {
        encode: |summon| {
            let mut saved = Compound::new();
            let owner = vec![(summon.owner >> 64) as i64, summon.owner as i64];
            saved.insert("owner".into(), Tag::LongArray(owner));
            saved.insert("ticks".into(), Tag::Int(summon.ticks));
            Ok(saved)
        },
        decode: |saved| {
            let (Some(Tag::LongArray(owner)), Some(Tag::Int(ticks))) =
                (saved.get(&"owner".into()), saved.get(&"ticks".into()))
            else {
                return Err(AttachmentError::Decode);
            };
            let [high, low] = owner[..] else {
                return Err(AttachmentError::Decode);
            };
            let owner = (u128::from(high as u64) << 64) | u128::from(low as u64);
            Ok(Summon {
                owner,
                ticks: *ticks,
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

pub fn owned(host: &mut dyn ServerHost, id: u32) -> Option<Summon> {
    OWNED.get_existing(host, Holder::Entity(id)).ok().flatten()
}

pub struct ZombieWand;

#[mod_api::horizon_part]
impl ItemPart for ZombieWand {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        super::hold(host, event)
    }
}

pub fn held(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    if last_held_tick(host, player) {
        summon(host, player);
    }
}

fn last_held_tick(host: &mut dyn ServerHost, player: u128) -> bool {
    let Some(game) = Game::new(host) else {
        return false;
    };
    let game = game.with_player(player, None);
    if game.main_hand().is_none_or(|s| s.item != WAND) {
        return false;
    }
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return false;
    };
    let Some(living) = game.host.living(entity) else {
        return false;
    };
    living.item_use_remaining(&*game.host) == Some(1)
}

fn summon(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    let mut game = Game::new(host)?.with_player(player, None);
    let at = hit_point(&game)?;
    let owner = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
    let dimension = owner.level(&*game.host)?.dimension_id().to_string();
    let id = game
        .host
        .summon(&dimension, LOYAL_ZOMBIE, at, Compound::default())?;
    let zombie = game.host.entity(id)?;
    let living = game.host.living(zombie)?;
    let strength = game.host.effect_key(STRENGTH)?;
    living.add_effect(
        &mut *game.host,
        &ActiveEffect::new(strength, LIFETIME, 1, false, true, true),
    );
    let _ = OWNED.set(
        &mut *game.host,
        Holder::Entity(id),
        Summon {
            owner: player,
            ticks: LIFETIME,
        },
    );
    game.damage_held(1);
    Some(())
}

fn hit_point(game: &Game) -> Option<[f64; 3]> {
    let [eye, view] = game.sight()?;
    let mut last = None;
    let mut t = 0.0;
    while t <= REACH {
        let point = [0, 1, 2].map(|i| eye[i] + view[i] * t);
        if game.native_block(point.map(|v| v.floor() as i32)) != AIR {
            return last;
        }
        last = Some(point);
        t += STEP;
    }
    None
}

pub fn ticked(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    if event.kind != LOYAL_ZOMBIE {
        return;
    }
    let Some(summon) = owned(host, event.entity) else {
        return;
    };
    if summon.ticks <= 0 {
        let _ = host.kill_mob(event.dimension, event.entity);
        return;
    }
    let next = Summon {
        ticks: summon.ticks - 1,
        ..summon.clone()
    };
    let _ = OWNED.set(host, Holder::Entity(event.entity), next);
    steer(host, &summon, event.entity);
}

fn is_player(host: &dyn ServerHost, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.kind(host))
        .is_some_and(|kind| kind.id(host) == "minecraft:player")
}

fn steer(host: &mut dyn ServerHost, summon: &Summon, zombie_id: u32) -> Option<()> {
    let zombie = host.entity(zombie_id)?;
    let level = zombie.level(host)?;
    let game = Game::at(host, level);
    let owner = game
        .level
        .entity_by_uuid(&*game.host, EntityUuid(summon.owner))?;
    let owner_living = game.host.living(owner)?;
    let mob = game.host.mob(zombie)?;
    let owner_id = owner.id();
    let foe = |host: &mut dyn ServerHost, candidate: u32| {
        candidate != owner_id
            && !is_player(&*host, candidate)
            && owned(host, candidate).is_none_or(|s| s.owner != summon.owner)
    };
    if let Some(current) = mob.target(&*game.host)
        && !foe(&mut *game.host, current.entity().id())
    {
        mob.set_target(&mut *game.host, None);
    }
    let hostile = owner_living.last_attacker(&*game.host).or_else(|| {
        owner_living
            .last_hurt_mob(&*game.host)
            .map(|(hurt, _)| hurt)
    })?;
    if !foe(&mut *game.host, hostile.id()) {
        return None;
    }
    let target = game.host.living(hostile)?;
    mob.set_target(&mut *game.host, Some(target));
    Some(())
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
    if event.kind == LOYAL_ZOMBIE && owned(host, event.entity).is_some() {
        event.drops.clear();
    }
    Flow::Continue
}

pub fn experience(host: &mut dyn ServerHost, event: &mut LivingExperienceDropEvent<'_>) -> Flow {
    if event.kind == LOYAL_ZOMBIE && owned(host, event.entity).is_some() {
        event.amount = 0;
    }
    Flow::Continue
}
