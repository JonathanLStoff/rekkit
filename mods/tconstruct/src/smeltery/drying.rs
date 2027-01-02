#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drying {
    pub input: &'static str,
    pub result: &'static str,
    pub time: u32,
}

pub const RECIPES: &[Drying] = &[
    Drying {
        input: "minecraft:beef",
        result: "tconstruct:jerky_beef",
        time: 6000,
    },
    Drying {
        input: "minecraft:chicken",
        result: "tconstruct:jerky_chicken",
        time: 6000,
    },
    Drying {
        input: "minecraft:porkchop",
        result: "tconstruct:jerky_pork",
        time: 6000,
    },
    Drying {
        input: "minecraft:mutton",
        result: "tconstruct:jerky_mutton",
        time: 6000,
    },
    Drying {
        input: "minecraft:cod",
        result: "tconstruct:jerky_fish",
        time: 6000,
    },
    Drying {
        input: "minecraft:rotten_flesh",
        result: "tconstruct:jerky_monster",
        time: 6000,
    },
    Drying {
        input: "minecraft:slime_ball",
        result: "tconstruct:jerky_blueslime",
        time: 6000,
    },
    Drying {
        input: "tconstruct:strange_food",
        result: "tconstruct:jerky_blood",
        time: 6000,
    },
];

pub fn recipe(input: &str) -> Option<&'static Drying> {
    RECIPES.iter().find(|recipe| recipe.input == input)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rack {
    pub item: Option<String>,
    pub progress: u32,
    pub time: u32,
}

impl Rack {
    pub fn put(&mut self, item: &str) {
        self.time = recipe(item).map_or(0, |found| found.time);
        self.progress = 0;
        self.item = Some(item.to_string());
    }

    pub fn take(&mut self) -> Option<String> {
        self.time = 0;
        self.progress = 0;
        self.item.take()
    }

    pub fn tick(&mut self) {
        if self.time == 0 {
            return;
        }
        self.progress = self.progress.saturating_add(1);
        if self.progress < self.time {
            return;
        }
        if let Some(found) = self.item.as_deref().and_then(recipe) {
            self.item = Some(found.result.to_string());
        }
        self.time = 0;
    }
}
