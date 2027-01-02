pub struct Provider {
    pub id: &'static str,
    pub stabilization: i32,
    pub minimum: i32,
    pub max_level: Option<u32>,
}

pub const PROVIDERS: [Provider; 20] = [
    Provider {
        id: "blindness",
        stabilization: 250,
        minimum: 375,
        max_level: Some(1),
    },
    Provider {
        id: "confusion",
        stabilization: 75,
        minimum: 300,
        max_level: Some(1),
    },
    Provider {
        id: "crumble",
        stabilization: 250,
        minimum: 500,
        max_level: Some(20),
    },
    Provider {
        id: "decay_black",
        stabilization: 500,
        minimum: 700,
        max_level: Some(1),
    },
    Provider {
        id: "decay_blue",
        stabilization: 300,
        minimum: 400,
        max_level: Some(1),
    },
    Provider {
        id: "decay_purple",
        stabilization: 300,
        minimum: 400,
        max_level: Some(1),
    },
    Provider {
        id: "decay_red",
        stabilization: 300,
        minimum: 400,
        max_level: Some(1),
    },
    Provider {
        id: "decay_white",
        stabilization: 750,
        minimum: 1000,
        max_level: Some(1),
    },
    Provider {
        id: "enemy_regeneration",
        stabilization: 75,
        minimum: 0,
        max_level: Some(10),
    },
    Provider {
        id: "erosion",
        stabilization: 100,
        minimum: 300,
        max_level: Some(2),
    },
    Provider {
        id: "explosion",
        stabilization: 50,
        minimum: 300,
        max_level: Some(20),
    },
    Provider {
        id: "fatigue",
        stabilization: 125,
        minimum: 0,
        max_level: Some(8),
    },
    Provider {
        id: "hunger",
        stabilization: 150,
        minimum: 150,
        max_level: Some(8),
    },
    Provider {
        id: "lightning",
        stabilization: 75,
        minimum: 0,
        max_level: Some(20),
    },
    Provider {
        id: "meteor",
        stabilization: 375,
        minimum: 525,
        max_level: None,
    },
    Provider {
        id: "poison",
        stabilization: 150,
        minimum: 150,
        max_level: Some(10),
    },
    Provider {
        id: "scorched",
        stabilization: 150,
        minimum: 225,
        max_level: Some(2),
    },
    Provider {
        id: "slow",
        stabilization: 75,
        minimum: 0,
        max_level: Some(9),
    },
    Provider {
        id: "volcano",
        stabilization: 225,
        minimum: 375,
        max_level: Some(3),
    },
    Provider {
        id: "weakness",
        stabilization: 75,
        minimum: 0,
        max_level: Some(10),
    },
];
