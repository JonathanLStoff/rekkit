#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub id: &'static str,
    pub duration_ticks: u32,
    pub amplifier: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltSpec {
    pub id: &'static str,
    pub damage_source: &'static str,
    pub immune_to: &'static str,
    pub direct_damage: f32,
    pub wet_damage: Option<f32>,
    pub effect: Option<Effect>,
    pub fire_ticks: u32,
    pub places_snow: bool,
    pub impact_particle: &'static str,
    pub impact_count: u32,
    pub gravity: f32,
    pub light: u32,
    pub launch_speed: f32,
    pub spread: f32,
}

impl BoltSpec {
    pub fn damage(&self, target: &str, target_wet: bool) -> f32 {
        if target == self.immune_to {
            return 0.0;
        }
        match self.wet_damage {
            Some(wet) if target_wet => wet,
            _ => self.direct_damage,
        }
    }

    pub fn status_applies(dealt: f32, living: bool) -> bool {
        dealt > 0.0 && living
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnRule {
    pub weight: u32,
    pub min_group: u32,
    pub max_group: u32,
    pub light_limit: bool,
    pub biomes: &'static [&'static str],
    pub removed_biomes: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobSpec {
    pub id: &'static str,
    pub max_health: f32,
    pub movement_speed: f32,
    pub follow_range: f32,
    pub melee_damage: f32,
    pub experience: u32,
    pub brightness: f32,
    pub render_light: u32,
    pub shadow_size: f32,
    pub ambient_roll: u32,
    pub ambient_particle: &'static str,
    pub ambient_sound: &'static str,
    pub idle_sounds: &'static [&'static str],
    pub attack_sound: &'static str,
    pub hurt_sound: &'static str,
    pub death_sound: &'static str,
    pub prey: &'static str,
    pub spawn: SpawnRule,
    pub egg: (u32, u32),
    pub bolt: BoltSpec,
}

const SPAWN_REMOVED: &[&str] = &["end"];
const FULL_BRIGHT: u32 = 15728880;

pub const BLAZE_BOLT: BoltSpec = BoltSpec {
    id: "blaze_bolt",
    damage_source: "blaze",
    immune_to: "blitz",
    direct_damage: 5.0,
    wet_damage: None,
    effect: None,
    fire_ticks: 100,
    places_snow: false,
    impact_particle: "cloud",
    impact_count: 8,
    gravity: 0.005,
    light: FULL_BRIGHT,
    launch_speed: 1.5,
    spread: 1.0,
};

pub const BLIZZ: MobSpec = MobSpec {
    id: "blizz",
    max_health: 20.0,
    movement_speed: 0.7,
    follow_range: 16.0,
    melee_damage: 6.0,
    experience: 10,
    brightness: 2.0,
    render_light: FULL_BRIGHT,
    shadow_size: 0.5,
    ambient_roll: 400,
    ambient_particle: "snowballpoof",
    ambient_sound: "mob/blizz/ambient",
    idle_sounds: &[
        "mob/blizz/breathe0",
        "mob/blizz/breathe1",
        "mob/blizz/breathe2",
    ],
    attack_sound: "mob/blizz/attack",
    hurt_sound: "mob.blaze.hit",
    death_sound: "mob.blaze.death",
    prey: "blaze",
    spawn: SpawnRule {
        weight: 10,
        min_group: 1,
        max_group: 4,
        light_limit: true,
        biomes: &["cold", "snowy"],
        removed_biomes: SPAWN_REMOVED,
    },
    egg: (14744575, 7071487),
    bolt: BoltSpec {
        id: "blizz_bolt",
        damage_source: "blizz",
        immune_to: "blizz",
        direct_damage: 5.0,
        wet_damage: Some(8.0),
        effect: Some(Effect {
            id: "minecraft:slowness",
            duration_ticks: 100,
            amplifier: 2,
        }),
        fire_ticks: 0,
        places_snow: true,
        impact_particle: "snowballpoof",
        impact_count: 8,
        gravity: 0.005,
        light: FULL_BRIGHT,
        launch_speed: 1.5,
        spread: 1.0,
    },
};

pub const BLITZ: MobSpec = MobSpec {
    id: "blitz",
    max_health: 20.0,
    movement_speed: 0.7,
    follow_range: 16.0,
    melee_damage: 6.0,
    experience: 10,
    brightness: 2.0,
    render_light: FULL_BRIGHT,
    shadow_size: 0.5,
    ambient_roll: 400,
    ambient_particle: "cloud",
    ambient_sound: "mob/blitz/ambient",
    idle_sounds: &[
        "mob/blitz/breathe0",
        "mob/blitz/breathe1",
        "mob/blitz/breathe2",
    ],
    attack_sound: "mob/blitz/attack",
    hurt_sound: "mob.blaze.hit",
    death_sound: "mob.blaze.death",
    prey: "villager",
    spawn: SpawnRule {
        weight: 10,
        min_group: 1,
        max_group: 4,
        light_limit: true,
        biomes: &["sandy"],
        removed_biomes: SPAWN_REMOVED,
    },
    egg: (15792383, 16773077),
    bolt: BoltSpec {
        id: "blitz_bolt",
        damage_source: "blitz",
        immune_to: "blitz",
        direct_damage: 5.0,
        wet_damage: None,
        effect: Some(Effect {
            id: "minecraft:nausea",
            duration_ticks: 100,
            amplifier: 2,
        }),
        fire_ticks: 0,
        places_snow: false,
        impact_particle: "cloud",
        impact_count: 8,
        gravity: 0.005,
        light: FULL_BRIGHT,
        launch_speed: 1.5,
        spread: 1.0,
    },
};

pub const BASALZ: MobSpec = MobSpec {
    id: "basalz",
    max_health: 20.0,
    movement_speed: 0.7,
    follow_range: 16.0,
    melee_damage: 6.0,
    experience: 10,
    brightness: 2.0,
    render_light: FULL_BRIGHT,
    shadow_size: 0.5,
    ambient_roll: 400,
    ambient_particle: "townaura",
    ambient_sound: "mob/basalz/ambient",
    idle_sounds: &["mob/basalz/breathe0", "mob/basalz/breathe1"],
    attack_sound: "mob/basalz/attack",
    hurt_sound: "mob.blaze.hit",
    death_sound: "mob.blaze.death",
    prey: "villager",
    spawn: SpawnRule {
        weight: 10,
        min_group: 1,
        max_group: 4,
        light_limit: true,
        biomes: &["wasteland"],
        removed_biomes: SPAWN_REMOVED,
    },
    egg: (6316128, 11774883),
    bolt: BoltSpec {
        id: "basalz_bolt",
        damage_source: "basalz",
        immune_to: "basalz",
        direct_damage: 5.0,
        wet_damage: None,
        effect: Some(Effect {
            id: "minecraft:weakness",
            duration_ticks: 100,
            amplifier: 2,
        }),
        fire_ticks: 0,
        places_snow: false,
        impact_particle: "explode",
        impact_count: 8,
        gravity: 0.005,
        light: FULL_BRIGHT,
        launch_speed: 1.5,
        spread: 1.0,
    },
};

pub const MOBS: [MobSpec; 3] = [BLIZZ, BLITZ, BASALZ];

pub const MELEE_RANGE: f32 = 2.0;
pub const SHOOT_RANGE: f32 = 30.0;
pub const MELEE_COOLDOWN: i32 = 20;
pub const WIND_UP_COOLDOWN: i32 = 60;
pub const BOLT_COOLDOWN: i32 = 6;
pub const RECOVER_COOLDOWN: i32 = 80;
pub const LAST_SHOT_STATE: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttackState {
    pub cooldown: i32,
    pub volley: u8,
    pub attack_mode: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Melee,
    Shoot,
    WindUp,
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackInput {
    pub distance: f32,
    pub vertical_overlap: bool,
}

pub fn step(state: AttackState, input: AttackInput) -> (Action, AttackState) {
    if state.cooldown <= 0 && input.distance < MELEE_RANGE && input.vertical_overlap {
        return (
            Action::Melee,
            AttackState {
                cooldown: MELEE_COOLDOWN,
                ..state
            },
        );
    }
    if input.distance < SHOOT_RANGE && state.cooldown == 0 {
        let volley = state.volley + 1;
        return match volley {
            1 => (
                Action::WindUp,
                AttackState {
                    cooldown: WIND_UP_COOLDOWN,
                    volley,
                    attack_mode: true,
                },
            ),
            2..=LAST_SHOT_STATE => (
                Action::Shoot,
                AttackState {
                    cooldown: BOLT_COOLDOWN,
                    volley,
                    attack_mode: true,
                },
            ),
            _ => (
                Action::Wait,
                AttackState {
                    cooldown: RECOVER_COOLDOWN,
                    volley: 0,
                    attack_mode: false,
                },
            ),
        };
    }
    (Action::Wait, state)
}
