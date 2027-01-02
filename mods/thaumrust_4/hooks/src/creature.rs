pub mod boss;
mod cultist;
mod fire_bat;
mod golem;
mod guardian;
pub(crate) mod mind;
mod pech;
mod portal;
mod praetor;
mod render;
mod saved;
mod slime;
mod swarm;
mod taintacle;
mod trade;
mod warden;
mod wisp;

use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

pub(super) const PREFIX: &str = "thaumrust_4:";
pub(super) const BRAINY: &str = "brainy_zombie";
pub(super) const GIANT: &str = "giant_brainy_zombie";
pub(super) const FIRE_BAT: &str = "fire_bat";
pub(super) const WISP: &str = "wisp";
pub(super) const PECH: &str = "pech";
pub(super) const TAINT_CHICKEN: &str = "taint_chicken";
pub(super) const TAINT_COW: &str = "taint_cow";
pub(super) const TAINT_PIG: &str = "taint_pig";
pub(super) const TAINT_SHEEP: &str = "taint_sheep";
pub(super) const TAINT_SPIDER: &str = "taint_spider";
pub(super) const TAINT_SWARM: &str = "taint_swarm";
pub(super) const THAUMIC_SLIME: &str = "thaumic_slime";
pub(super) const TAINTACLE: &str = "taintacle";
pub(super) const MIND_SPIDER: &str = "mind_spider";
pub(super) const CULTIST_KNIGHT: &str = "cultist_knight";
pub(super) const CULTIST_CLERIC: &str = "cultist_cleric";
pub(super) const GUARDIAN: &str = "eldritch_guardian";
pub(super) const WARDEN: &str = "eldritch_warden";
pub(super) const GOLEM: &str = "eldritch_golem";
pub(super) const PRAETOR: &str = "cultist_leader";
pub(super) const GIANT_BOSS: &str = "taintacle_giant";
pub(super) const PORTAL: &str = "cultist_portal";
const SCALE: &str = "minecraft:scale";
const ATTACK: &str = "minecraft:attack_damage";
const GIANT_BASE: f64 = 2.2;
const GIANT_ATTACK: f64 = 7.0;
const GIANT_BOSS_ATTACK: f64 = 9.0;
const ANGER_START: f64 = 1.0;
const ANGER_STEP: f64 = 0.1;
const ANGER_MAX: f64 = 2.0;
const ANGER_DECAY: f64 = 0.002;

type Row = (&'static str, &'static str, &'static [(&'static str, f64)]);
type Plan = (Vec<(i32, GoalSpec)>, Vec<(i32, GoalSpec)>);

const DECLARED: &[Row] = &[
    (
        BRAINY,
        "minecraft:zombie",
        &[
            ("minecraft:max_health", 25.0),
            (ATTACK, 5.0),
            ("minecraft:armor", 3.0),
        ],
    ),
    (
        GIANT,
        "minecraft:zombie",
        &[
            ("minecraft:max_health", 60.0),
            (ATTACK, GIANT_ATTACK),
            (SCALE, GIANT_BASE),
        ],
    ),
    (
        FIRE_BAT,
        "minecraft:parrot",
        &[("minecraft:max_health", 5.0), (ATTACK, 1.0)],
    ),
    (
        WISP,
        "minecraft:parrot",
        &[("minecraft:max_health", 22.0), (ATTACK, 3.0)],
    ),
    (
        PECH,
        "minecraft:zombie",
        &[
            ("minecraft:max_health", 30.0),
            (ATTACK, 6.0),
            ("minecraft:armor", 2.0),
        ],
    ),
    (
        TAINTACLE,
        "minecraft:zombie",
        &[("minecraft:max_health", 50.0), (ATTACK, 7.0)],
    ),
    (
        TAINT_CHICKEN,
        "minecraft:parrot",
        &[
            ("minecraft:max_health", 8.0),
            (ATTACK, 3.0),
            ("minecraft:armor", 2.0),
        ],
    ),
    (
        TAINT_COW,
        "minecraft:wolf",
        &[("minecraft:max_health", 40.0), (ATTACK, 6.0)],
    ),
    (
        TAINT_PIG,
        "minecraft:wolf",
        &[
            ("minecraft:max_health", 20.0),
            (ATTACK, 4.0),
            ("minecraft:armor", 2.0),
        ],
    ),
    (
        TAINT_SHEEP,
        "minecraft:wolf",
        &[
            ("minecraft:max_health", 20.0),
            (ATTACK, 3.0),
            ("minecraft:armor", 1.0),
        ],
    ),
    (
        TAINT_SPIDER,
        "minecraft:spider",
        &[("minecraft:max_health", 5.0), (ATTACK, 2.0)],
    ),
    (
        TAINT_SWARM,
        "minecraft:parrot",
        &[("minecraft:max_health", 30.0), (ATTACK, 2.0)],
    ),
    (
        THAUMIC_SLIME,
        "minecraft:slime",
        &[("minecraft:max_health", 1.0), (ATTACK, 1.0)],
    ),
    (
        GUARDIAN,
        "minecraft:zombie",
        &[("minecraft:max_health", 50.0), (ATTACK, 7.0)],
    ),
    (
        MIND_SPIDER,
        "minecraft:spider",
        &[("minecraft:max_health", 1.0), (ATTACK, 1.0)],
    ),
    (
        CULTIST_KNIGHT,
        "minecraft:husk",
        &[("minecraft:max_health", 36.0), (ATTACK, 4.0)],
    ),
    (
        CULTIST_CLERIC,
        "minecraft:husk",
        &[
            ("minecraft:max_health", 30.0),
            (ATTACK, 4.0),
            ("minecraft:armor", 4.0),
        ],
    ),
    (
        WARDEN,
        "minecraft:zombie",
        &[("minecraft:max_health", 200.0), (ATTACK, 10.0)],
    ),
    (
        GOLEM,
        "minecraft:zombie",
        &[("minecraft:max_health", 250.0), (ATTACK, 10.0)],
    ),
    (
        PRAETOR,
        "minecraft:husk",
        &[("minecraft:max_health", 125.0), (ATTACK, 5.0)],
    ),
    (
        PORTAL,
        "minecraft:zombie",
        &[("minecraft:max_health", 500.0)],
    ),
    (
        GIANT_BOSS,
        "minecraft:zombie",
        &[("minecraft:max_health", 125.0), (ATTACK, 9.0)],
    ),
];

static ANGER: Mutex<Option<HashMap<u32, f64>>> = Mutex::new(None);

fn creature(kind: &str) -> Option<&str> {
    kind.strip_prefix(PREFIX)
        .filter(|name| DECLARED.iter().any(|row| row.0 == *name))
}

pub fn register(r: &mut dyn Registrar) {
    boss::register(r);
    for &(name, template, attributes) in DECLARED {
        let attributes: Vec<(String, f64)> = attributes
            .iter()
            .map(|(key, value)| ((*key).into(), *value))
            .collect();
        if let Err(error) = r.declare_entity_attributes(name, template, attributes) {
            log::error!("thaumrust_4:{name}: {error:?}");
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    render::register(event);
}

fn walker_goals() -> Plan {
    let goals = vec![
        (1, GoalSpec::Float),
        (
            2,
            GoalSpec::MeleeAttack {
                speed: 1.0,
                follow_unseen: true,
            },
        ),
        (
            5,
            GoalSpec::Stroll {
                speed: 1.0,
                interval: 120,
                water_avoiding: None,
                swim: false,
                flying: false,
            },
        ),
        (
            6,
            GoalSpec::LookAtPlayer {
                range: 8.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            },
        ),
        (7, GoalSpec::RandomLookAround),
    ];
    let targets = vec![(3, GoalSpec::HurtByTarget { alert: true })];
    (goals, targets)
}

fn hostile_goals() -> Plan {
    let (goals, mut targets) = walker_goals();
    targets.push((
        2,
        GoalSpec::NearestTarget {
            prey: MobFilter::Player,
            must_see: false,
            must_reach: false,
            interval: 10,
        },
    ));
    (goals, targets)
}

fn harmless_goals() -> Plan {
    let (goals, _) = walker_goals();
    let goals = goals
        .into_iter()
        .filter(|(_, goal)| !matches!(goal, GoalSpec::MeleeAttack { .. }))
        .collect();
    (goals, Vec::new())
}

fn tainted_animal_goals() -> Plan {
    let (goals, mut targets) = hostile_goals();
    targets.push((
        4,
        GoalSpec::NearestTarget {
            prey: MobFilter::Species(
                [
                    "minecraft:villager",
                    "minecraft:chicken",
                    "minecraft:cow",
                    "minecraft:pig",
                    "minecraft:sheep",
                ]
                .map(String::from)
                .into(),
            ),
            must_see: false,
            must_reach: false,
            interval: 10,
        },
    ));
    (goals, targets)
}

fn flyer_goals() -> Plan {
    let goals = vec![
        (1, GoalSpec::Float),
        (
            5,
            GoalSpec::Stroll {
                speed: 1.0,
                interval: 60,
                water_avoiding: None,
                swim: false,
                flying: true,
            },
        ),
        (
            6,
            GoalSpec::LookAtPlayer {
                range: 8.0,
                probability: 0.05,
                only_horizontal: false,
                mobs: false,
                only: None,
            },
        ),
        (7, GoalSpec::RandomLookAround),
    ];
    let targets = vec![
        (2, GoalSpec::HurtByTarget { alert: true }),
        (
            3,
            GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: true,
                must_reach: false,
                interval: 10,
            },
        ),
    ];
    (goals, targets)
}

pub fn join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    let Some(kind) = creature(event.kind) else {
        return;
    };
    if kind == MIND_SPIDER {
        mind::joined(host, event.entity);
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(mob), Some(living)) = (host.mob(entity), host.living(entity)) else {
        return;
    };
    for goal in mob.goals(host).unwrap_or_default() {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }
    mob.set_baby(host, false);

    let (goals, targets) = match kind {
        FIRE_BAT | WISP | TAINT_SWARM => flyer_goals(),
        TAINT_CHICKEN | TAINT_COW | TAINT_PIG | TAINT_SHEEP => tainted_animal_goals(),
        MIND_SPIDER if saved::read(host, event.entity).harmless => harmless_goals(),
        MIND_SPIDER => hostile_goals(),
        TAINT_SPIDER | THAUMIC_SLIME | CULTIST_KNIGHT | CULTIST_CLERIC | GUARDIAN | WARDEN
        | GOLEM | PRAETOR | GIANT_BOSS | PORTAL => hostile_goals(),
        _ => walker_goals(),
    };
    let mut added = goals
        .iter()
        .all(|(priority, goal)| mob.add_goal(host, *priority, goal));
    added &= targets
        .iter()
        .all(|(priority, goal)| mob.add_target_goal(host, *priority, goal));
    if !added {
        log::warn!("thaumrust_4:{kind}: a goal was refused");
    }

    match kind {
        GIANT => {
            living.set_attribute_base(host, SCALE, GIANT_BASE);
            if let Ok(mut anger) = ANGER.lock() {
                anger
                    .get_or_insert_with(HashMap::new)
                    .insert(event.entity, ANGER_START);
            }
        }
        WISP => wisp::join(event.entity),
        THAUMIC_SLIME => slime::join(host, event.entity),
        TAINT_SWARM => swarm::join(host, event.entity, false),
        PECH => pech::join(host, event.entity),
        CULTIST_KNIGHT | CULTIST_CLERIC => cultist::dress(host, event.entity, kind),
        WARDEN => warden::joined(host, event.entity),
        GOLEM => golem::joined(host, event.entity),
        PRAETOR => praetor::joined(host, event.entity),
        PORTAL => portal::joined(host, event.entity),
        _ => {}
    }
}

pub fn hit(event: &mut LivingIncomingDamageEvent<'_>) {
    match creature(event.kind) {
        Some(kind) if boss::is_boss(kind) => boss::hit(event.entity as u32, kind, event),
        Some(GIANT) => {
            if let Ok(mut anger) = ANGER.lock() {
                let level = anger
                    .get_or_insert_with(HashMap::new)
                    .entry(event.entity as u32)
                    .or_insert(ANGER_START);
                *level = (*level + ANGER_STEP).min(ANGER_MAX);
            }
        }
        Some(PECH) => pech::hit(event.entity as u32),
        _ => {}
    }
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    match creature(event.kind) {
        Some(GIANT) => giant_tick(host, event.entity),
        Some(FIRE_BAT) => fire_bat::tick(host, event.entity),
        Some(WISP) => wisp::tick(host, event.entity),
        Some(THAUMIC_SLIME) => slime::tick(host, event.entity),
        Some(TAINT_SWARM) => swarm::tick(host, event.entity),
        Some(TAINTACLE) => taintacle::tick(host, event.entity),
        Some(PECH) => pech::tick(host, event.entity),
        Some(GUARDIAN) => guardian::tick(host, event.entity),
        Some(CULTIST_CLERIC) => cultist::tick(host, event.entity),
        Some(MIND_SPIDER) => mind::tick(host, event.entity),
        Some(WARDEN) => warden::tick(host, event.entity),
        Some(GOLEM) => golem::tick(host, event.entity),
        Some(PRAETOR) => praetor::tick(host, event.entity),
        Some(PORTAL) => portal::tick(host, event.entity),
        Some(GIANT_BOSS) => boss_giant_tick(host, event.entity),
        _ => {}
    }
}

fn boss_giant_tick(host: &mut dyn ServerHost, id: u32) {
    let mut state = boss::load(host, id);
    if let Some(health) = boss::common(host, id, &mut state, GIANT_BOSS_ATTACK) {
        boss::store(host, id, state, health);
    }
    taintacle::tick(host, id);
}

pub fn death(host: &mut dyn ServerHost, event: &LivingDeathPostEvent<'_>) {
    slime::split(host, event.entity);
    boss::close(host, event.entity);
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    match creature(event.kind) {
        Some(THAUMIC_SLIME) => slime::drops(host, event),
        Some(GUARDIAN) => guardian::drops(host, event.entity, event),
        Some(MIND_SPIDER) => event.drops.clear(),
        Some(kind) if boss::is_boss(kind) => boss::drops(host, event.entity, kind, event),
        _ => {}
    }
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if creature(event.kind) != Some(PECH) {
        return None;
    }
    let stack = event.stack?;
    let player = host.acting_player()?.uuid();
    pech::interact(host, event.entity as u32, player, stack)
}

fn giant_tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    let Ok(mut anger) = ANGER.lock() else {
        return;
    };
    let level = anger
        .get_or_insert_with(HashMap::new)
        .entry(id)
        .or_insert(ANGER_START);
    if *level > ANGER_START {
        *level = (*level - ANGER_DECAY).max(ANGER_START);
    }
    let level = *level;
    drop(anger);
    living.set_attribute_base(host, SCALE, 1.2 + level);
    living.set_attribute_base(host, ATTACK, GIANT_ATTACK + (level - ANGER_START) * 5.0);
}

pub fn forget() {
    boss::forget();
    if let Ok(mut anger) = ANGER.lock() {
        *anger = None;
    }
    wisp::forget();
    slime::forget();
    swarm::forget();
    taintacle::forget();
    pech::forget();
}
