use super::row;
use mod_api::*;
use rekkit_hooks::Game;

const DATA: &str = "data";
const LOVE_TICKS: i64 = 600;
const REST_TICKS: i64 = 6000;
const MATE_RANGE: f64 = 8.0;
const SHEAR_REST_TICKS: i64 = 6000;
const SHEARS: &str = "minecraft:shears";
const BONE: &str = "minecraft:bone";
const COOKIE: &str = "minecraft:cookie";
const WOOL: &str = "minecraft:white_wool";

#[derive(Default, Clone)]
struct Breed {
    kind: String,
    love_until: i64,
    rest_until: i64,
    sheared_until: i64,
}

static BREED: AttachmentType<Breed> = AttachmentType {
    namespace: "twilight_forust",
    name: "breed",
    default: Breed::default,
    codec: Some(AttachmentCodec {
        encode: |breed| {
            let mut nbt = Compound::default();
            let text = format!(
                "{}|{}|{}|{}",
                breed.kind, breed.love_until, breed.rest_until, breed.sheared_until
            );
            nbt.insert(DATA.into(), Tag::String(text.as_str().into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let text = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy().to_string(),
                _ => String::new(),
            };
            parse(&text).ok_or(AttachmentError::Decode)
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn parse(text: &str) -> Option<Breed> {
    let mut parts = text.split('|');
    let kind = parts.next()?.to_string();
    let love_until = parts.next()?.parse().ok()?;
    let rest_until = parts.next()?.parse().ok()?;
    let sheared_until = parts.next()?.parse().ok()?;
    Some(Breed {
        kind,
        love_until,
        rest_until,
        sheared_until,
    })
}

fn breed_of<S: AttachmentStore + ?Sized>(host: &mut S, id: u32) -> Breed {
    BREED
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn keep(host: &mut dyn ServerHost, id: u32, breed: Breed) {
    if let Err(error) = BREED.set(host, Holder::Entity(id), breed) {
        log::error!("twilight_forust: a breeding state was not saved: {error:?}");
    }
}

fn food(name: &str) -> Option<&'static str> {
    match name {
        "bighorn" | "deer" => Some("minecraft:wheat"),
        "boar" | "bunny" => Some("minecraft:carrot"),
        _ => None,
    }
}

pub(super) fn roll(seed: u64, sides: u64) -> u64 {
    seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) % sides
}

fn dist_sqr(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

pub(super) fn flee_from_players(walk: f64, sprint: f64) -> GoalSpec {
    GoalSpec::AvoidEntity {
        what: MobFilter::Player,
        max_dist: 4.0,
        walk,
        sprint,
    }
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    let row = row(event.kind)?;
    let stack = event.stack?;
    let id = event.entity as u32;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    let item = game.item_id(stack.item());
    if row.template == "minecraft:parrot" {
        return Some(if item == COOKIE {
            InteractionResult::Fail
        } else {
            InteractionResult::Pass
        });
    }
    if row.template == "minecraft:wolf" && item == BONE {
        return Some(InteractionResult::Fail);
    }
    let done = if row.name == "bighorn" && item == SHEARS {
        shear(&mut game, id, row.name)
    } else if food(row.name) == Some(item.as_str()) {
        love(&mut game, id, row.name)
    } else {
        false
    };
    done.then_some(InteractionResult::Success)
}

fn love(game: &mut Game<'_>, id: u32, name: &str) -> bool {
    let now = game.game_time();
    let mut breed = breed_of(&mut *game.host, id);
    if breed.love_until > now || breed.rest_until > now {
        return false;
    }
    if !game.consume_held() {
        return false;
    }
    breed.kind = name.into();
    breed.love_until = now + LOVE_TICKS;
    keep(&mut *game.host, id, breed);
    true
}

fn shear(game: &mut Game<'_>, id: u32, name: &str) -> bool {
    let now = game.game_time();
    let mut breed = breed_of(&mut *game.host, id);
    if breed.sheared_until > now {
        return false;
    }
    let Some(entity) = game.host.entity(id) else {
        return false;
    };
    let (Some(pos), Some(level)) = (entity.position(&*game.host), entity.level(&*game.host)) else {
        return false;
    };
    let Some(key) = game.key(WOOL) else {
        return false;
    };
    let count = 1 + roll(now as u64 ^ u64::from(id), 3) as u32;
    let Some(stack) = ItemStack::new(key, count) else {
        return false;
    };
    game.damage_held(1);
    let _ = level.spawn_item(&mut *game.host, pos[0], pos[1] + 0.5, pos[2], stack, 10);
    breed.kind = name.into();
    breed.sheared_until = now + SHEAR_REST_TICKS;
    keep(&mut *game.host, id, breed);
    true
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Some(row) = row(event.kind) else {
        return;
    };
    if food(row.name).is_none() {
        return;
    }
    let id = event.entity;
    let Some(entity) = host.entity(id) else {
        return;
    };
    let mut breed = breed_of(host, id);
    if breed.love_until == 0 {
        return;
    }
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let now = Game::at(host, level).game_time();
    if breed.love_until <= now || breed.rest_until > now {
        return;
    }
    let min = pos.map(|v| v - MATE_RANGE);
    let max = pos.map(|v| v + MATE_RANGE);
    let mut partner = None;
    for mate in level.entities_in(&*host, min, max).unwrap_or_default() {
        let Some(at) = mate.position(&*host) else {
            continue;
        };
        let d = dist_sqr(pos, at);
        if d <= 0.0 || d > MATE_RANGE * MATE_RANGE {
            continue;
        }
        let other = mate.id();
        let other_breed = breed_of(host, other);
        if other_breed.kind == row.name
            && other_breed.love_until > now
            && other_breed.rest_until <= now
        {
            partner = Some((other, at, other_breed));
            break;
        }
    }
    let Some((other, at, mut other_breed)) = partner else {
        return;
    };
    let mid = [
        (pos[0] + at[0]) / 2.0,
        (pos[1] + at[1]) / 2.0,
        (pos[2] + at[2]) / 2.0,
    ];
    let Some(child) = level.spawn_mob(host, event.kind, mid, SpawnReason::Breeding) else {
        return;
    };
    if let Some(mob) = host.mob(child) {
        mob.set_baby(host, true);
    }
    breed.love_until = 0;
    breed.rest_until = now + REST_TICKS;
    other_breed.love_until = 0;
    other_breed.rest_until = now + REST_TICKS;
    keep(host, id, breed);
    keep(host, other, other_breed);
}
