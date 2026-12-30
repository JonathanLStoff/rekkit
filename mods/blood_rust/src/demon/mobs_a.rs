pub struct Mob {
    pub name: &'static str,

    pub shoots: Option<[u32; 2]>,

    pub leaps: Option<f32>,

    pub hunts_players: bool,

    pub ambient: Option<&'static str>,
    pub hurt: Option<&'static str>,
    pub death: Option<&'static str>,
    pub volume: f32,
}

pub const MOBS: [Mob; 8] = [
    Mob {
        name: "fallen_angel",
        shoots: Some([40, 40]),
        leaps: None,
        hunts_players: true,
        ambient: None,
        hurt: None,
        death: Some("minecraft:entity.wolf.death"),
        volume: 0.4,
    },
    Mob {
        name: "lower_guardian",
        shoots: None,
        leaps: None,
        hunts_players: true,
        ambient: None,
        hurt: Some("minecraft:entity.iron_golem.hurt"),
        death: Some("minecraft:entity.iron_golem.death"),
        volume: 1.0,
    },
    Mob {
        name: "bile_demon",
        shoots: None,
        leaps: None,
        hunts_players: false,
        ambient: None,
        hurt: Some("minecraft:entity.iron_golem.hurt"),
        death: Some("minecraft:entity.iron_golem.death"),
        volume: 1.0,
    },
    Mob {
        name: "winged_fire_demon",
        shoots: Some([40, 40]),
        leaps: None,
        hunts_players: true,
        ambient: Some("minecraft:entity.blaze.ambient"),
        hurt: Some("minecraft:entity.blaze.hurt"),
        death: Some("minecraft:entity.blaze.death"),
        volume: 0.4,
    },
    Mob {
        name: "small_earth_golem",
        shoots: Some([25, 25]),
        leaps: None,
        hunts_players: true,
        ambient: None,
        hurt: Some("minecraft:entity.iron_golem.hurt"),
        death: Some("minecraft:entity.iron_golem.death"),
        volume: 0.4,
    },
    Mob {
        name: "ice_demon",
        shoots: Some([30, 50]),
        leaps: None,
        hunts_players: true,
        ambient: None,
        hurt: Some("minecraft:entity.iron_golem.hurt"),
        death: Some("minecraft:entity.iron_golem.death"),
        volume: 0.4,
    },
    Mob {
        name: "boulder_fist",
        shoots: None,
        leaps: Some(0.4),
        hunts_players: true,
        ambient: Some("minecraft:entity.wolf.ambient"),
        hurt: Some("minecraft:entity.wolf.hurt"),
        death: Some("minecraft:entity.wolf.death"),
        volume: 0.4,
    },
    Mob {
        name: "shade",
        shoots: None,
        leaps: None,
        hunts_players: true,
        ambient: None,
        hurt: None,
        death: None,
        volume: 0.4,
    },
];

pub const GRUNT: Mob = Mob {
    name: "minor_demon_grunt",
    shoots: Some([40, 40]),
    leaps: None,
    hunts_players: true,
    ambient: None,
    hurt: None,
    death: Some("minecraft:entity.wolf.death"),
    volume: 0.4,
};

pub const ELEMENTAL: Mob = Mob {
    name: "elemental",
    shoots: None,
    leaps: None,
    hunts_players: false,
    ambient: None,
    hurt: None,
    death: None,
    volume: 0.4,
};

pub const BRAWL: f64 = 5.0;
pub const BRAWL_SPEED: f64 = 1.2;

pub const CALL: f64 = 25.0;

pub const PUNCH: &str = "minecraft:entity.iron_golem.attack";

pub const FIREBALL: (&str, f32) = ("minecraft:entity.ghast.shoot", 2.0);

pub fn named(name: &str) -> Option<&'static Mob> {
    if name.starts_with(GRUNT.name) {
        return Some(&GRUNT);
    }
    if name.ends_with("_elemental") {
        return Some(&ELEMENTAL);
    }
    MOBS.iter().find(|mob| mob.name == name)
}

pub fn aim(feet: f64, height: f64) -> f64 {
    feet + height / 1.5
}

pub fn roll(random: f64, spread: u32) -> f32 {
    (random * f64::from(spread)).floor() as f32
}

pub fn wait([near, end]: [u32; 2], far: f64, range: f64) -> i32 {
    (f64::from(near) + f64::from(end - near) * (far / range).min(1.0)) as i32
}

pub fn wolfish(hunting: bool, weak: bool, third: bool) -> &'static str {
    match (hunting, third, weak) {
        (true, ..) => "minecraft:entity.wolf.growl",
        (_, true, true) => "minecraft:entity.wolf.whine",
        (_, true, false) => "minecraft:entity.wolf.pant",
        _ => "minecraft:entity.wolf.ambient",
    }
}

pub fn frost(at: [f64; 3]) -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    (-2..=2).flat_map(move |dx| {
        (-2..=2).flat_map(move |dy| (-2..=2).map(move |dz| [x + dx, y + dy, z + dz]))
    })
}
pub const FREEZE: f64 = 0.25;
