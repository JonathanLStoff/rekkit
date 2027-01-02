use super::{ammo, bow};
use crate::blocks::slime_tnt;
use ex::ranged::{self, RangedKind};
use mod_api::*;
use rekkit_hooks::{Game, Stack};

pub const ENTITY: &str = "tconstruct:projectile";
const HOLD_TICKS: i32 = 72_000;
const GRAVITY: f64 = 0.05;
const STUCK_TICKS: u32 = 1200;
const HIT_REACH: f64 = 0.5;
const PICKUP_REACH: f64 = 1.5;
const THROW_DRAW_TICKS: u32 = 20;
const JAVELIN_DRAW_TICKS: u32 = 17;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flight {
    pub ammo: Option<Compound>,
    pub shooter: Option<u128>,
    pub damage: f32,
    pub break_percent: f32,
    pub thrown: bool,
    pub critical: bool,
    pub burning: bool,
    pub stuck: Option<u32>,
    pub prev: Option<[f64; 3]>,
}

impl Flight {
    fn encode(&self) -> Compound {
        let mut saved = Compound::new();
        if let Some(ammo) = &self.ammo {
            saved.insert("ammo".into(), Tag::Compound(ammo.clone()));
        }
        if let Some(shooter) = self.shooter {
            saved.insert(
                "shooter".into(),
                Tag::String(shooter.to_string().as_str().into()),
            );
        }
        saved.insert("damage".into(), Tag::Int(self.damage.to_bits() as i32));
        saved.insert(
            "break".into(),
            Tag::Int(self.break_percent.to_bits() as i32),
        );
        saved.insert("thrown".into(), Tag::Int(i32::from(self.thrown)));
        saved.insert("critical".into(), Tag::Int(i32::from(self.critical)));
        saved.insert("burning".into(), Tag::Int(i32::from(self.burning)));
        saved.insert(
            "stuck".into(),
            Tag::Int(self.stuck.map_or(-1, |t| t as i32)),
        );
        if let Some(prev) = self.prev {
            saved.insert(
                "prev".into(),
                Tag::List(prev.iter().map(|v| Tag::Double(v.to_bits())).collect()),
            );
        }
        saved
    }

    fn decode(saved: &Compound) -> Option<Self> {
        let int = |key: &str| match saved.get(&key.into()) {
            Some(Tag::Int(value)) => Some(*value),
            _ => None,
        };
        let ammo = match saved.get(&"ammo".into()) {
            Some(Tag::Compound(value)) => Some(value.clone()),
            _ => None,
        };
        let shooter = match saved.get(&"shooter".into()) {
            Some(Tag::String(value)) => value.to_string().ok().and_then(|s| s.parse().ok()),
            _ => None,
        };
        let stuck = int("stuck")?;
        let prev = match saved.get(&"prev".into()) {
            Some(Tag::List(values)) => {
                let bits: Vec<u64> = values
                    .iter()
                    .filter_map(|tag| match tag {
                        Tag::Double(bits) => Some(*bits),
                        _ => None,
                    })
                    .collect();
                <[u64; 3]>::try_from(bits)
                    .ok()
                    .map(|b| b.map(f64::from_bits))
            }
            _ => None,
        };
        Some(Self {
            ammo,
            shooter,
            damage: f32::from_bits(int("damage")? as u32),
            break_percent: f32::from_bits(int("break")? as u32),
            thrown: int("thrown")? != 0,
            critical: int("critical").is_some_and(|value| value != 0),
            burning: int("burning").is_some_and(|value| value != 0),
            stuck: u32::try_from(stuck).ok(),
            prev,
        })
    }
}

pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    vel: [f64; 3],
    mut flight: Flight,
) -> Option<EntityRef> {
    flight.prev = Some(pos);
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.velocity = vel;
    let Some(entity) = level.spawn_entity(host, ENTITY, pos, &spawn) else {
        log::error!("tconstruct: a projectile could not be spawned as {ENTITY}");
        return None;
    };
    if !save(host, entity, &flight) {
        entity.discard(host);
        return None;
    }
    Some(entity)
}

static FLIGHT: AttachmentType<Flight> = AttachmentType {
    namespace: "tconstruct",
    name: "projectile_flight",
    default: Flight::default,
    codec: Some(AttachmentCodec {
        encode: |flight| Ok(flight.encode()),
        decode: |saved| Flight::decode(saved).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shown {
    pub item: String,
    pub stuck: bool,
}

pub static SHOWN: AttachmentType<Shown> = AttachmentType {
    namespace: "tconstruct",
    name: "projectile_shown",
    default: Shown::default,
    codec: Some(AttachmentCodec {
        encode: |shown| {
            let mut saved = Compound::new();
            saved.insert("item".into(), Tag::String(shown.item.as_str().into()));
            saved.insert("stuck".into(), Tag::Int(i32::from(shown.stuck)));
            Ok(saved)
        },
        decode: |saved| {
            let item = match saved.get(&"item".into()) {
                Some(Tag::String(value)) => value.to_string().unwrap_or_default(),
                _ => String::new(),
            };
            let stuck = matches!(saved.get(&"stuck".into()), Some(Tag::Int(1)));
            Ok(Shown { item, stuck })
        },
    }),
    copy_on_death: false,
    sync: true,
};

fn save(host: &mut dyn ServerHost, entity: EntityRef, flight: &Flight) -> bool {
    match FLIGHT.set(host, Holder::Entity(entity.id()), flight.clone()) {
        Ok(_) => {}
        Err(error) => {
            log::error!("tconstruct: a projectile's flight was refused: {error:?}");
            return false;
        }
    }
    let item = match flight.ammo.as_ref().and_then(|ammo| ammo.get(&"id".into())) {
        Some(Tag::String(id)) => id.to_string().unwrap_or_default(),
        _ => String::new(),
    };
    let shown = Shown {
        item,
        stuck: flight.stuck.is_some(),
    };
    match SHOWN.set(host, Holder::Entity(entity.id()), shown) {
        Ok(_) => true,
        Err(error) => {
            log::error!("tconstruct: a projectile's look was refused: {error:?}");
            false
        }
    }
}

fn load(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Flight> {
    FLIGHT
        .get_existing(host, Holder::Entity(entity.id()))
        .ok()
        .flatten()
}

fn nearby_player(host: &dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> Option<PlayerRef> {
    let low = pos.map(|c| c - PICKUP_REACH);
    let high = pos.map(|c| c + PICKUP_REACH);
    level
        .entities_in(host, low, high)?
        .into_iter()
        .find_map(|entity| {
            let uuid = entity.known_uuid(host)?;
            let player = host.player(uuid)?;
            (entity.is_alive(host) == Some(true) && player.is_spectator(host) == Some(false))
                .then_some(player)
        })
}

fn hit_target(
    host: &dyn ServerHost,
    level: LevelRef,
    me: EntityRef,
    shooter: Option<u128>,
    from: [f64; 3],
    to: [f64; 3],
) -> Option<EntityRef> {
    let length = (0..3)
        .map(|axis| (to[axis] - from[axis]).powi(2))
        .sum::<f64>()
        .sqrt();
    let steps = (length / HIT_REACH).ceil().max(1.0) as u32;
    (0..=steps).find_map(|step| {
        let t = f64::from(step) / f64::from(steps);
        let pos = [0, 1, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * t);
        hit_at(host, level, me, shooter, pos)
    })
}

fn hit_at(
    host: &dyn ServerHost,
    level: LevelRef,
    me: EntityRef,
    shooter: Option<u128>,
    pos: [f64; 3],
) -> Option<EntityRef> {
    let low = pos.map(|c| c - HIT_REACH);
    let high = pos.map(|c| c + HIT_REACH);
    level
        .entities_in(host, low, high)?
        .into_iter()
        .find(|other| {
            other.id() != me.id()
                && host.living(*other).is_some()
                && other.is_alive(host) == Some(true)
                && other
                    .known_uuid(host)
                    .is_none_or(|uuid| host.player(uuid).is_none() && Some(uuid) != shooter)
        })
}

fn travel(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    vel: [f64; 3],
) -> ([f64; 3], bool) {
    let end = [0, 1, 2].map(|axis| pos[axis] + vel[axis]);
    level
        .clip(host, pos, end, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .map_or((end, false), |hit| (hit.location, true))
}

fn breaks(host: &mut dyn ServerHost, level: LevelRef, percent: f32) -> bool {
    let chance = f64::from(ranged::break_chance(percent));
    level
        .with_random(host, |random| random.next_double())
        .is_some_and(|roll| roll < chance)
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(mut flight) = load(host, entity) else {
        entity.discard(host);
        return;
    };
    let (Some(level), Some(pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    if let Some(ticks) = flight.stuck {
        if ticks >= STUCK_TICKS {
            entity.discard(host);
            return;
        }
        if let Some(player) = nearby_player(host, level, pos) {
            let stack = flight
                .ammo
                .as_ref()
                .and_then(|saved| ItemStack::from_nbt(&*host, saved));
            if let Some(stack) = stack {
                if breaks(host, level, flight.break_percent) {
                    entity.discard(host);
                    return;
                }
                let rest = match Game::new(host) {
                    Some(game) => {
                        let mut game = game.with_player(player.uuid(), None);
                        let landed = game.stack(&stack);
                        ammo::refill(&mut game, &landed)
                            .map(|rest| game.engine(&rest).unwrap_or_else(|| stack.clone()))
                    }
                    None => Some(stack.clone()),
                };
                match rest {
                    None => {
                        entity.discard(host);
                        return;
                    }
                    Some(rest) => {
                        if player.give_stack(host, rest).is_ok() {
                            entity.discard(host);
                            return;
                        }
                    }
                }
            }
        }
        flight.stuck = Some(ticks + 1);
        save(host, entity, &flight);
        return;
    }
    let Some(vel) = entity.velocity(host) else {
        return;
    };
    let from = flight.prev.unwrap_or(pos);
    flight.prev = Some(pos);
    let (at, stopped) = travel(&*host, level, pos, vel);
    let _ = entity.teleport_to(host, at, None);
    if let Some(target) = hit_target(&*host, level, entity, flight.shooter, from, at) {
        let cause = if flight.thrown {
            "minecraft:thrown"
        } else {
            "minecraft:arrow"
        };
        let mut damage = flight.damage;
        if flight.critical {
            let bonus = level
                .with_random(host, |random| random.next_double())
                .unwrap_or(0.0);
            damage += (bonus * f64::from(flight.damage / 2.0 + 2.0)).floor() as f32;
        }
        if target.hurt(host, cause, damage, None, None) != Some(true) {
            log::warn!("tconstruct: a projectile's hit on a target was refused");
        }
        flight.stuck = Some(0);
        let _ = entity.set_velocity(host, [0.0; 3]);
    } else if stopped || entity.on_ground(host) == Some(true) {
        flight.stuck = Some(0);
        let _ = entity.set_velocity(host, [0.0; 3]);
        let speed = vel.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0e-6);
        let struck = [0, 1, 2].map(|axis| (at[axis] + vel[axis] / speed * 0.1).floor() as i32);
        if flight.burning && !slime_tnt::strike(host, level, struck) {
            let below = [
                at[0].floor() as i32,
                at[1].floor() as i32 - 1,
                at[2].floor() as i32,
            ];
            slime_tnt::ignite(host, level, below, slime_tnt::LIT_FUSE);
        }
    } else {
        let ahead = [
            (at[0] + vel[0]).floor() as i32,
            (at[1] + vel[1]).floor() as i32,
            (at[2] + vel[2]).floor() as i32,
        ];
        if flight.burning && slime_tnt::strike(host, level, ahead) {
            flight.stuck = Some(0);
            let _ = entity.set_velocity(host, [0.0; 3]);
        } else {
            let _ = entity.set_velocity(host, [vel[0], vel[1] - GRAVITY, vel[2]]);
        }
    }
    save(host, entity, &flight);
}

struct Part;

#[mod_api::horizon_part]
impl EntityPart for Part {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

struct Thrown {
    kind: &'static RangedKind,
}

fn throw_draw(kind: &RangedKind) -> u32 {
    match kind.id {
        "javelin" => JAVELIN_DRAW_TICKS,
        "throwing_knife" => 15,
        "shuriken" => 1,
        _ => THROW_DRAW_TICKS,
    }
}

fn usable(stack: &ItemStack) -> bool {
    !crate::tool_data::read(stack).is_some_and(|tool| tool.broken) && ammo::stored(stack) != Some(0)
}

#[mod_api::horizon_part]
impl ItemPart for Thrown {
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
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let held_ticks = (HOLD_TICKS - event.time_left).max(0) as u32;
        let progress = ranged::progress(held_ticks, ranged::draw_ticks(throw_draw(self.kind)));
        if !ranged::can_release(progress, self.kind.minimum_draw) {
            return;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let held = game.stack(event.stack);
        let one = Stack {
            count: 1,
            ..held.clone()
        };
        let Some(mut engine) = game.engine(&one) else {
            return;
        };
        ammo::forget(&mut engine);
        let Some(saved) = engine.to_nbt(&*game.host) else {
            return;
        };
        let Some(sight) = game.sight() else {
            return;
        };
        let speed = self.kind.fixed_speed.unwrap_or(1.0) as f64;
        let wobble =
            f64::from(ranged::accuracy(self.kind.accuracy, progress) * bow::SPREAD) * speed;
        let mut vel = sight[1].map(|c| c * speed);
        for axis in &mut vel {
            *axis += (bow::unit(&mut game) * 2.0 - 1.0) * wobble;
        }
        let base = self.kind.base_attack as f32;
        let flight = Flight {
            ammo: Some(saved),
            shooter: Some(player),
            damage: ranged::damage(1.0, base, base, false, self.kind.damage_mod),
            break_percent: 0.0,
            thrown: true,
            critical: false,
            burning: false,
            stuck: None,
            prev: None,
        };
        if launch(game.host, game.level, sight[0], vel, flight).is_none() {
            log::warn!(
                "tconstruct: a thrown {} could not be launched",
                self.kind.id
            );
            return;
        }
        if game.is_creative() {
            return;
        }
        let mut stack = event.stack.clone();
        if self.kind.id == "shuriken" {
            let mut tool = crate::tool_data::of(&stack, self.kind.id);
            let unbreaking = tool.level("unbreaking");
            let costs = ranged::costs_durability(unbreaking, &mut |n| {
                ((bow::unit(&mut game) * f64::from(n)) as u32).min(n.saturating_sub(1))
            });
            if costs {
                tool.damage += 1;
                if tool.damage >= tool.durability() {
                    tool.broken = true;
                }
                crate::tool_data::write(&mut stack, &tool);
            }
        }
        let held = game.stack(&stack);
        let Some(rest) = ammo::spend(&game, &held) else {
            return;
        };
        game.set_held(&rest);
    }
}

pub fn register(r: &mut dyn Registrar) {
    if let Err(error) = r.declare_general_entity(
        "projectile",
        GeneralEntityCategory::Misc,
        0.5,
        0.5,
        GeneralSavePolicy::NoSave,
        true,
        4,
        1,
        1,
        &[],
    ) {
        log::error!("tconstruct: the projectile entity was refused: {error:?}");
    }
    r.entity_part(ENTITY, Part);
    for id in ["throwing_knife", "shuriken", "javelin"] {
        let Some(kind) = ranged::kind(id) else {
            continue;
        };
        let key = r.item_key(&format!("tconstruct:{id}"));
        r.item_part(key, Thrown { kind });
    }
}

pub fn arrow_flight(ammo: &Compound, shooter: Option<u128>, damage: f32) -> Flight {
    Flight {
        ammo: Some(ammo.clone()),
        shooter,
        damage,
        break_percent: ammo::BREAK_PERCENT,
        thrown: false,
        critical: false,
        burning: false,
        stuck: None,
        prev: None,
    }
}
