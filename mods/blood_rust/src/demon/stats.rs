pub struct Demon {
    pub name: &'static str,
    pub java_id: &'static str,
    pub width: f32,
    pub height: f32,

    pub health: [f32; 2],

    pub speed: f32,
    pub melee: Melee,

    pub on_hit: &'static [Hit],
    pub ranged: Ranged,
    pub drop: Drop,

    pub fire_immune: bool,
}

impl Demon {
    pub fn is_grunt(&self) -> bool {
        self.name.starts_with("minor_demon_grunt")
    }

    pub fn tameable(&self) -> bool {
        matches!(self.drop, Drop::Crystal) && !self.is_grunt()
    }
}

pub fn meat(item: &str) -> Option<f32> {
    Some(match item {
        "minecraft:porkchop" | "minecraft:beef" => 3.0,
        "minecraft:cooked_porkchop" | "minecraft:cooked_beef" => 8.0,
        "minecraft:chicken" => 2.0,
        "minecraft:cooked_chicken" => 6.0,
        "minecraft:rotten_flesh" => 4.0,
        _ => return None,
    })
}

pub enum Melee {
    Fixed { untamed: f32, tamed: f32 },

    Roll { base: f32, spread: u32 },
}

pub enum Hit {
    Kick(f32),

    Burn(u32),

    Lift(f32),

    Damage(f32),

    Potion {
        potion: Potion,
        ticks: u32,
        level: u32,
    },
}

pub enum Potion {
    Inhibit,
    Drowning,
    Vanilla(&'static str),
}

pub enum Ranged {
    None,

    Projectile {
        kind: &'static str,
        speed: f32,
        arg_a: u32,
        arg_b: u32,
    },
}

pub enum Drop {
    Crystal,

    Loot,
}

const INHIBIT: Hit = Hit::Potion {
    potion: Potion::Inhibit,
    ticks: 150,
    level: 0,
};

const fn grunt(
    name: &'static str,
    java_id: &'static str,
    on_hit: &'static [Hit],
    shot: &'static str,
    melee: f32,
    shot_damage: u32,
) -> Demon {
    Demon {
        name,
        java_id,
        width: 0.7,
        height: 1.8,
        health: [200.0, 200.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: melee,
            tamed: melee,
        },
        on_hit,
        ranged: Ranged::Projectile {
            kind: shot,
            speed: 1.8,
            arg_a: shot_damage,
            arg_b: 600,
        },
        drop: Drop::Crystal,
        fire_immune: false,
    }
}

pub const DEMONS: &[Demon] = &[
    grunt("minor_demon_grunt_guardian", "AW020", &[], "holy", 25.0, 20),
    Demon {
        fire_immune: true,
        ..grunt(
            "minor_demon_grunt_guardian_fire",
            "AW021",
            &[Hit::Burn(300)],
            "fire",
            25.0,
            20,
        )
    },
    grunt(
        "minor_demon_grunt_guardian_ice",
        "AW023",
        &[],
        "ice",
        25.0,
        20,
    ),
    grunt(
        "minor_demon_grunt_guardian_earth",
        "AW024",
        &[Hit::Potion {
            potion: Potion::Vanilla("field_76421_d"),
            ticks: 200,
            level: 4,
        }],
        "explosion",
        25.0,
        20,
    ),
    grunt(
        "minor_demon_grunt_guardian_wind",
        "AW022",
        &[Hit::Lift(4.0)],
        "wind_gust",
        25.0,
        20,
    ),
    grunt("minor_demon_grunt", "AW015", &[], "holy", 20.0, 15),
    Demon {
        fire_immune: true,
        ..grunt(
            "minor_demon_grunt_fire",
            "AW016",
            &[Hit::Burn(200)],
            "fire",
            20.0,
            15,
        )
    },
    grunt("minor_demon_grunt_ice", "AW018", &[], "ice", 20.0, 15),
    grunt(
        "minor_demon_grunt_earth",
        "AW019",
        &[Hit::Potion {
            potion: Potion::Vanilla("field_76421_d"),
            ticks: 200,
            level: 2,
        }],
        "explosion",
        20.0,
        15,
    ),
    grunt(
        "minor_demon_grunt_wind",
        "AW017",
        &[Hit::Lift(3.0)],
        "wind_gust",
        20.0,
        15,
    ),
    Demon {
        name: "fallen_angel",
        java_id: "AW001FallenAngel",
        width: 0.7,
        height: 1.8,
        health: [50.0, 50.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 2.0,
            tamed: 4.0,
        },
        on_hit: &[],
        ranged: Ranged::Projectile {
            kind: "holy",
            speed: 1.8,
            arg_a: 5,
            arg_b: 600,
        },
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "lower_guardian",
        java_id: "AW002",
        width: 0.7,
        height: 1.8,
        health: [30.0, 50.0],
        speed: 0.3,
        melee: Melee::Roll {
            base: 7.0,
            spread: 15,
        },
        on_hit: &[Hit::Kick(0.4)],
        ranged: Ranged::None,
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "bile_demon",
        java_id: "AW003",
        width: 1.3,
        height: 2.0,
        health: [200.0, 100.0],
        speed: 0.2,
        melee: Melee::Roll {
            base: 7.0,
            spread: 15,
        },
        on_hit: &[Hit::Kick(0.4)],
        ranged: Ranged::None,
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "winged_fire_demon",
        java_id: "AW004",
        width: 0.7,
        height: 1.8,
        health: [200.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 2.0,
            tamed: 4.0,
        },
        on_hit: &[],
        ranged: Ranged::Projectile {
            kind: "fire",
            speed: 1.8,
            arg_a: 20,
            arg_b: 600,
        },
        drop: Drop::Crystal,
        fire_immune: true,
    },
    Demon {
        name: "small_earth_golem",
        java_id: "AW005",
        width: 0.2,
        height: 1.0,
        health: [10.0, 20.0],
        speed: 0.4,
        melee: Melee::Fixed {
            untamed: 2.0,
            tamed: 4.0,
        },
        on_hit: &[],
        ranged: Ranged::Projectile {
            kind: "mud",
            speed: 1.8,
            arg_a: 3,
            arg_b: 600,
        },
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "ice_demon",
        java_id: "AW006",
        width: 0.5,
        height: 2.0,
        health: [30.0, 50.0],
        speed: 0.4,
        melee: Melee::Fixed {
            untamed: 2.0,
            tamed: 4.0,
        },
        on_hit: &[],
        ranged: Ranged::Projectile {
            kind: "ice",
            speed: 1.8,
            arg_a: 3,
            arg_b: 600,
        },
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "boulder_fist",
        java_id: "AW007",
        width: 0.8,
        height: 1.2,
        health: [50.0, 60.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[],
        ranged: Ranged::None,
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "shade",
        java_id: "AW008",
        width: 0.8,
        height: 2.0,
        health: [100.0, 50.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[],
        ranged: Ranged::None,
        drop: Drop::Crystal,
        fire_immune: false,
    },
    Demon {
        name: "air_elemental",
        java_id: "AW009",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[Hit::Lift(3.0), INHIBIT],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: false,
    },
    Demon {
        name: "water_elemental",
        java_id: "AW010",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[
            Hit::Potion {
                potion: Potion::Drowning,
                ticks: 100,
                level: 2,
            },
            INHIBIT,
        ],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: false,
    },
    Demon {
        name: "earth_elemental",
        java_id: "AW011",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[
            Hit::Damage(10.0),
            Hit::Potion {
                potion: Potion::Vanilla("field_76421_d"),
                ticks: 100,
                level: 4,
            },
            INHIBIT,
        ],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: false,
    },
    Demon {
        name: "fire_elemental",
        java_id: "AW012",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[Hit::Burn(200), INHIBIT],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: true,
    },
    Demon {
        name: "shade_elemental",
        java_id: "AW013",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[
            Hit::Potion {
                potion: Potion::Vanilla("field_76440_q"),
                ticks: 100,
                level: 1,
            },
            INHIBIT,
            Hit::Potion {
                potion: Potion::Vanilla("field_76439_r"),
                ticks: 100,
                level: 0,
            },
        ],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: false,
    },
    Demon {
        name: "holy_elemental",
        java_id: "AW014",
        width: 0.5,
        height: 1.0,
        health: [100.0, 100.0],
        speed: 0.3,
        melee: Melee::Fixed {
            untamed: 7.0,
            tamed: 6.0,
        },
        on_hit: &[
            Hit::Damage(15.0),
            INHIBIT,
            Hit::Potion {
                potion: Potion::Vanilla("field_76436_u"),
                ticks: 100,
                level: 1,
            },
        ],
        ranged: Ranged::None,
        drop: Drop::Loot,
        fire_immune: false,
    },
];
