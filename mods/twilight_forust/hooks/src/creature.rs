use mod_api::*;

mod animals;
mod beetles;
mod bites;
mod boss_models;
pub(super) mod druid;
mod flying;
pub(super) mod minotaur;
mod redcap;
mod render;
mod shy;
mod slime;
mod sun;
mod swarm;
mod tower;

pub(super) const PREFIX: &str = "twilight_forust:";

pub(super) struct Row {
    pub name: &'static str,
    pub template: &'static str,
    pub health: f64,
    pub attack: f64,
    pub speed: f64,
    pub hostile: bool,
    pub flying: bool,
}

pub(super) const ROWS: &[Row] = &[
    Row {
        name: "bighorn",
        template: "minecraft:wolf",
        health: 8.0,
        attack: 0.0,
        speed: 0.23,
        hostile: false,
        flying: false,
    },
    Row {
        name: "boar",
        template: "minecraft:wolf",
        health: 10.0,
        attack: 2.0,
        speed: 0.25,
        hostile: false,
        flying: false,
    },
    Row {
        name: "deer",
        template: "minecraft:wolf",
        health: 10.0,
        attack: 0.0,
        speed: 0.2,
        hostile: false,
        flying: false,
    },
    Row {
        name: "tiny_bird",
        template: "minecraft:parrot",
        health: 1.0,
        attack: 0.0,
        speed: 0.18,
        hostile: false,
        flying: true,
    },
    Row {
        name: "mobile_firefly",
        template: "minecraft:parrot",
        health: 6.0,
        attack: 0.0,
        speed: 0.1,
        hostile: false,
        flying: true,
    },
    Row {
        name: "death_tome",
        template: "minecraft:parrot",
        health: 20.0,
        attack: 0.0,
        speed: 0.25,
        hostile: true,
        flying: true,
    },
    Row {
        name: "tower_ghast",
        template: "minecraft:ghast",
        health: 30.0,
        attack: 0.0,
        speed: 0.0,
        hostile: true,
        flying: true,
    },
    Row {
        name: "raven",
        template: "minecraft:parrot",
        health: 10.0,
        attack: 0.0,
        speed: 0.25,
        hostile: false,
        flying: true,
    },
    Row {
        name: "penguin",
        template: "minecraft:parrot",
        health: 10.0,
        attack: 0.0,
        speed: 0.25,
        hostile: false,
        flying: false,
    },
    Row {
        name: "squirrel",
        template: "minecraft:wolf",
        health: 1.0,
        attack: 0.0,
        speed: 0.38,
        hostile: false,
        flying: false,
    },
    Row {
        name: "bunny",
        template: "minecraft:wolf",
        health: 1.0,
        attack: 0.0,
        speed: 0.25,
        hostile: false,
        flying: false,
    },
    Row {
        name: "redcap",
        template: "minecraft:zombie",
        health: 20.0,
        attack: 4.0,
        speed: 0.28,
        hostile: true,
        flying: false,
    },
    Row {
        name: "redcap_sapper",
        template: "minecraft:zombie",
        health: 30.0,
        attack: 6.0,
        speed: 0.28,
        hostile: true,
        flying: false,
    },
    Row {
        name: "kobold",
        template: "minecraft:zombie",
        health: 13.0,
        attack: 3.0,
        speed: 0.28,
        hostile: true,
        flying: false,
    },
    Row {
        name: "hostile_wolf",
        template: "minecraft:wolf",
        health: 8.0,
        attack: 4.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
    Row {
        name: "mist_wolf",
        template: "minecraft:wolf",
        health: 30.0,
        attack: 6.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
    Row {
        name: "hedge_spider",
        template: "minecraft:spider",
        health: 16.0,
        attack: 2.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
    Row {
        name: "swarm_spider",
        template: "minecraft:cave_spider",
        health: 3.0,
        attack: 2.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
    Row {
        name: "king_spider",
        template: "minecraft:spider",
        health: 30.0,
        attack: 6.0,
        speed: 0.35,
        hostile: true,
        flying: false,
    },
    Row {
        name: "mosquito_swarm",
        template: "minecraft:parrot",
        health: 12.0,
        attack: 1.0,
        speed: 0.23,
        hostile: true,
        flying: true,
    },
    Row {
        name: "skeleton_druid",
        template: "minecraft:skeleton",
        health: 20.0,
        attack: 0.0,
        speed: 0.25,
        hostile: true,
        flying: false,
    },
    Row {
        name: "wraith",
        template: "minecraft:skeleton",
        health: 20.0,
        attack: 5.0,
        speed: 0.5,
        hostile: true,
        flying: false,
    },
    Row {
        name: "minotaur",
        template: "minecraft:zombie",
        health: 30.0,
        attack: 7.0,
        speed: 0.25,
        hostile: true,
        flying: false,
    },
    Row {
        name: "maze_slime",
        template: "minecraft:slime",
        health: 16.0,
        attack: 5.0,
        speed: 0.2,
        hostile: true,
        flying: false,
    },
    Row {
        name: "slime_beetle",
        template: "minecraft:spider",
        health: 20.0,
        attack: 4.0,
        speed: 0.23,
        hostile: true,
        flying: false,
    },
    Row {
        name: "fire_beetle",
        template: "minecraft:spider",
        health: 20.0,
        attack: 2.0,
        speed: 0.23,
        hostile: true,
        flying: false,
    },
    Row {
        name: "pinch_beetle",
        template: "minecraft:spider",
        health: 20.0,
        attack: 3.0,
        speed: 0.23,
        hostile: true,
        flying: false,
    },
    Row {
        name: "tower_golem",
        template: "minecraft:zombie",
        health: 40.0,
        attack: 9.0,
        speed: 0.25,
        hostile: true,
        flying: false,
    },
    Row {
        name: "towerwood_borer",
        template: "minecraft:silverfish",
        health: 15.0,
        attack: 5.0,
        speed: 0.27,
        hostile: true,
        flying: false,
    },
    Row {
        name: "tower_broodling",
        template: "minecraft:cave_spider",
        health: 3.0,
        attack: 2.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
    Row {
        name: "boggard",
        template: "minecraft:zombie",
        health: 14.0,
        attack: 5.0,
        speed: 0.28,
        hostile: true,
        flying: false,
    },
    Row {
        name: "loyal_zombie",
        template: "minecraft:zombie",
        health: 40.0,
        attack: 7.0,
        speed: 0.3,
        hostile: true,
        flying: false,
    },
];

pub(crate) fn clear() {
    beetles::clear();
    bites::clear();
    flying::clear();
    minotaur::clear();
    shy::clear();
    sun::clear();
    tower::clear();
}

pub(super) fn row(kind: &str) -> Option<&'static Row> {
    let name = kind.strip_prefix(PREFIX)?;
    ROWS.iter().find(|row| row.name == name)
}

pub fn register(r: &mut dyn Registrar) {
    for row in ROWS {
        let mut attributes: Vec<(String, f64)> = vec![
            ("minecraft:max_health".into(), row.health),
            ("minecraft:movement_speed".into(), row.speed),
        ];
        attributes.push(("minecraft:attack_damage".into(), row.attack));
        if let Err(error) = r.declare_entity_attributes(row.name, row.template, attributes) {
            log::error!(
                "twilight_forust: attributes for {} not declared: {error:?}",
                row.name
            );
        }
        let rule = SpawnPlacementRule {
            placement: SpawnPlacementType::OnGround,
            heightmap: Heightmap::MotionBlockingNoLeaves,
            spawnable_on: None,
            light: if row.hostile {
                SpawnLight::Dark
            } else {
                SpawnLight::Any
            },
            biome_tag: None,
        };
        if let Err(error) = r.declare_spawn_placement(row.name, rule) {
            log::error!(
                "twilight_forust: spawn placement for {} not declared: {error:?}",
                row.name
            );
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    render::register(event);
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    animals::interact(host, event)
}

type Prioritised = Vec<(i32, GoalSpec)>;

fn goal_set(row: &Row) -> (Prioritised, Prioritised) {
    let boggard = row.name == "boggard";
    let mut goals = vec![(1, GoalSpec::Float)];
    if boggard {
        goals.push((
            3,
            GoalSpec::MeleeAttack {
                speed: 0.28,
                follow_unseen: true,
            },
        ));
    } else if row.hostile && !row.flying {
        goals.push((
            2,
            GoalSpec::MeleeAttack {
                speed: 1.0,
                follow_unseen: true,
            },
        ));
    }
    match row.name {
        "tiny_bird" => goals.push((2, animals::flee_from_players(0.23, 0.23))),
        "squirrel" | "bunny" => goals.push((2, animals::flee_from_players(0.38, 0.4))),
        _ => {}
    }
    goals.push((
        5,
        GoalSpec::Stroll {
            speed: 1.0,
            interval: 120,
            water_avoiding: None,
            swim: false,
            flying: row.flying,
        },
    ));
    goals.push((
        6,
        GoalSpec::LookAtPlayer {
            range: 8.0,
            probability: 0.02,
            only_horizontal: false,
            mobs: false,
            only: None,
        },
    ));
    goals.push((7, GoalSpec::RandomLookAround));
    let mut targets = vec![(
        if boggard { 1 } else { 2 },
        GoalSpec::HurtByTarget { alert: true },
    )];
    if row.hostile && row.name != "loyal_zombie" {
        targets.push((
            if boggard { 2 } else { 3 },
            GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: !boggard,
                must_reach: false,
                interval: 10,
            },
        ));
    }
    (goals, targets)
}

pub fn join(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    let Some(row) = row(event.kind) else {
        return;
    };
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    for goal in mob.goals(host).unwrap_or_default() {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }
    mob.set_baby(host, false);
    mob.set_can_pick_up_loot(host, false);

    let (goals, targets) = goal_set(row);
    for (priority, goal) in &goals {
        mob.add_goal(host, *priority, goal);
    }
    for (priority, goal) in &targets {
        mob.add_target_goal(host, *priority, goal);
    }
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    druid::poison(host, event);
    flying::impact(host, event);
}

pub fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.container.new_damage() > 0.0 {
        shy::struck(event.entity as u32);
    }
    if [
        "minecraft:in_fire",
        "minecraft:lava",
        "minecraft:hot_floor",
        "minecraft:arrow",
    ]
    .contains(&event.source.damage_type)
    {
        sun::other_fire(event.entity as u32);
    }
    tower::hurt(event);
}
pub fn died(_host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
    sun::forget(event.entity);
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    shy::cool(event.entity);
    tower::lift_tick(host, event.entity);
    flying::tick(host, event.entity, event.kind);
    let Some(row) = row(event.kind) else {
        return;
    };
    sun::cancel(host, event.entity, row.name);
    if row.name == "hostile_wolf" && peaceful(host, event.entity) {
        if let Some(entity) = host.entity(event.entity) {
            entity.discard(host);
        }
        return;
    }
    match row.name {
        "maze_slime" => slime::first_tick(host, event.entity),
        "swarm_spider" => swarm::first_tick(host, event.entity),
        "king_spider" => swarm::king_first_tick(host, event.entity),
        "tower_golem" => tower::golem_tick(event.entity),
        "tower_broodling" => tower::broodling_tick(host, event.entity),
        "bighorn" | "deer" | "boar" | "bunny" => animals::tick(host, event),
        "mosquito_swarm" => bites::tick(host, event.entity),
        "skeleton_druid" => druid::druid_tick(host, event.entity),
        "wraith" => druid::wraith_tick(host, event.entity),
        "boggard" => {
            if !shy::tick(host, event.entity) {
                minotaur::charge_tick(host, event.entity);
            }
        }
        "redcap" => {
            if !shy::tick(host, event.entity) {
                redcap::tick(host, event.entity);
            }
        }
        "redcap_sapper" => {
            if !shy::tick(host, event.entity) {
                redcap::tick(host, event.entity);
            }
            redcap::plant(host, event.entity);
        }
        "minotaur" => minotaur::charge_tick(host, event.entity),
        "slime_beetle" => beetles::slime_tick(host, event.entity),
        "fire_beetle" => beetles::fire_tick(host, event.entity),
        "pinch_beetle" => beetles::pinch_tick(host, event.entity),
        _ => {}
    }
}

fn peaceful(host: &mut dyn ServerHost, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.level(host))
        .is_some_and(|level| level.difficulty(host) == Some("peaceful"))
}

pub fn sound(host: HostSide, event: &mut PlayLevelSoundAtEntityEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let Some(kind) = event.entity.kind(&*host).map(|k| k.id(&*host)) else {
        return Flow::Continue;
    };
    let Some(row) = row(&kind) else {
        return Flow::Continue;
    };
    let vanilla = event.sound.namespace() == "minecraft";
    let path = event.sound.path();
    if row.template == "minecraft:parrot" && vanilla && path.starts_with("entity.parrot.imitate") {
        return Flow::Cancel;
    }
    if row.name == "tower_golem" && vanilla && path.starts_with("entity.zombie") {
        let golem = if path.ends_with("step") {
            "entity.iron_golem.step"
        } else if path.ends_with("death") {
            "entity.iron_golem.death"
        } else {
            "entity.iron_golem.hurt"
        };
        if let Ok(id) = Identifier::parse(&format!("minecraft:{golem}")) {
            *event.sound = id;
        }
    }
    Flow::Continue
}
