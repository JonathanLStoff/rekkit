//! The arcane pressure plate: its three settings, who presses it in each, its signal and its sounds
//! (`BlockWoodenDevice` meta 2 and 3, `TileArcanePressurePlate`).

use crate::warding::{Person, Ward};

pub const BLOCK: &str = crate::warding::PLATE;

/// How often a pressed plate looks whether someone still stands on it, in ticks.
pub const CHECK_TICKS: i32 = 20;
pub const POWER: i32 = 15;

/// A sound with its volume and pitch.
pub type Sound = (&'static str, f32, f32);
/// The original's `random.click`.
const CLICK: &str = "minecraft:block.lever.click";
pub const PRESSED: Sound = (CLICK, 0.2, 0.6);
pub const RELEASED: Sound = (CLICK, 0.2, 0.5);
pub const CHANGED: Sound = (CLICK, 0.1, 0.9);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Setting {
    #[default]
    Everything,
    /// Living things, but not the owner and guests.
    Others,
    /// The owner and guests.
    Owner,
}

impl Setting {
    /// From the block state's `setting`.
    pub fn from_property(value: &str) -> Self {
        match value {
            "1" => Self::Others,
            "2" => Self::Owner,
            _ => Self::Everything,
        }
    }

    pub fn property(self) -> &'static str {
        match self {
            Self::Everything => "0",
            Self::Others => "1",
            Self::Owner => "2",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Everything => "It will now trigger on everything.",
            Self::Others => "It will now trigger on everything except you.",
            Self::Owner => "It will now trigger on just you.",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Everything => Self::Others,
            Self::Others => Self::Owner,
            Self::Owner => Self::Everything,
        }
    }

    /// The setting after a player's click; None if they may not change it, which they are not told.
    pub fn clicked(self, ward: &Ward, player: &Person) -> Option<Self> {
        ward.may_share(player).then(|| self.next())
    }

    /// Whether `visitor` presses a plate of these people.
    pub fn pressed_by(self, ward: &Ward, visitor: &Visitor) -> bool {
        match (self, visitor) {
            (Self::Everything, _) | (Self::Others, Visitor::Mob) => true,
            (Self::Others, Visitor::Player(player)) => !ward.may_use(player),
            (Self::Owner, Visitor::Player(player)) => ward.may_use(player),
            (Self::Others | Self::Owner, Visitor::Thing) | (Self::Owner, Visitor::Mob) => false,
        }
    }
}

/// What stands on a plate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Visitor {
    /// Not alive: a dropped item, an arrow.
    Thing,
    Mob,
    Player(Person),
}

/// Whether this kind of entity never presses a plate: the bat, and the game's newer kinds without a body.
pub fn never_presses(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:bat"
            | "minecraft:marker"
            | "minecraft:interaction"
            | "minecraft:block_display"
            | "minecraft:item_display"
            | "minecraft:text_display"
    )
}

/// The space above the plate at `pos` that it senses: 2 pixels in from each side, 4 pixels high.
pub fn sensed(pos: [i32; 3]) -> [[f64; 3]; 2] {
    let [x, y, z] = pos.map(f64::from);
    [[x + 0.125, y, z + 0.125], [x + 0.875, y + 0.25, z + 0.875]]
}

/// The signal of a plate; `direct` is the strong one, which only the block below gets.
pub fn signal(pressed: bool, direct: bool, side_is_down: bool) -> i32 {
    if pressed && (!direct || side_is_down) {
        POWER
    } else {
        0
    }
}

/// How many ticks are left until a plate pressed at `since` is looked at. A tick may come early: one asked for
/// when it was pressed before. Without `since` (the world was closed meanwhile) it is due.
pub fn wait(since: Option<i64>, now: i64) -> i32 {
    let passed = since.map_or(i64::from(CHECK_TICKS), |since| now - since);
    match i32::try_from(passed) {
        Ok(passed @ 0..CHECK_TICKS) => CHECK_TICKS - passed,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warding::{Access, Guest};
    use serde_json::Value;

    const ALL: [Setting; 3] = [Setting::Everything, Setting::Others, Setting::Owner];

    fn person(name: &str, id: u128) -> Person {
        Person {
            name: name.into(),
            id: Some(id),
        }
    }

    /// Ann's plate, with Bob let in by an iron key and Cid by a gold one.
    fn ward() -> Ward {
        let guest = |name, id, access| Guest {
            person: person(name, id),
            access,
        };
        Ward {
            owner: Some(person("Ann", 1)),
            guests: vec![guest("Bob", 2, Access::Use), guest("Cid", 3, Access::Share)],
        }
    }

    #[test]
    fn clicks_go_round_the_three_settings_with_their_messages() {
        let (ward, ann) = (ward(), person("Ann", 1));
        let mut setting = Setting::default();
        let mut told = Vec::new();
        for _ in 0..3 {
            setting = setting.clicked(&ward, &ann).unwrap();
            told.push(setting.message());
        }
        let messages = [
            "It will now trigger on everything except you.",
            "It will now trigger on just you.",
            "It will now trigger on everything.",
        ];
        assert_eq!(told, messages);
        assert_eq!(setting, Setting::Everything);
    }

    #[test]
    fn only_the_owner_and_a_gold_keys_guest_change_the_setting() {
        for setting in ALL {
            let click = |id, name| setting.clicked(&ward(), &person(name, id));
            assert!(click(1, "Ann").is_some() && click(3, "Cid").is_some());
            assert_eq!(click(2, "Bob"), None);
            assert_eq!(click(4, "Dee"), None);
            assert_eq!(setting.clicked(&Ward::default(), &person("Ann", 1)), None);
        }
    }

    #[test]
    fn who_presses_it_in_each_setting() {
        let presses = |visitor: Visitor| ALL.map(|setting| setting.pressed_by(&ward(), &visitor));
        assert_eq!(presses(Visitor::Thing), [true, false, false]);
        assert_eq!(presses(Visitor::Mob), [true, true, false]);
        for (name, id) in [("Ann", 1), ("Bob", 2), ("Cid", 3)] {
            let player = Visitor::Player(person(name, id));
            assert_eq!(presses(player), [true, false, true], "{name}");
        }
        let stranger = Visitor::Player(person("Dee", 4));
        assert_eq!(presses(stranger.clone()), [true, true, false]);
        // Without an owner everyone is a stranger.
        let nobody = Ward::default();
        assert!(Setting::Others.pressed_by(&nobody, &stranger));
        assert!(!Setting::Owner.pressed_by(&nobody, &stranger));
    }

    #[test]
    fn a_bat_never_presses_it() {
        assert!(never_presses("minecraft:bat"));
        assert!(!never_presses("minecraft:pig") && !never_presses("minecraft:item"));
    }

    #[test]
    fn it_senses_four_pixels_up() {
        let space = [[-3.875, 64.0, 5.125], [-3.125, 64.25, 5.875]];
        assert_eq!(sensed([-4, 64, 5]), space);
    }

    #[test]
    fn strong_power_goes_down_only() {
        assert_eq!(signal(true, false, false), 15);
        assert_eq!(signal(true, false, true), 15);
        assert_eq!(signal(true, true, true), 15);
        assert_eq!(signal(true, true, false), 0);
        assert_eq!(signal(false, false, true), 0);
        assert_eq!(signal(false, true, true), 0);
    }

    #[test]
    fn a_tick_that_comes_early_waits_for_the_rest() {
        assert_eq!(wait(Some(100), 100), 20);
        assert_eq!(wait(Some(100), 105), 15);
        assert_eq!(wait(Some(100), 120), 0);
        assert_eq!(wait(Some(100), 900), 0);
        assert_eq!(wait(None, 5), 0);
        // The time was set back.
        assert_eq!(wait(Some(100), 50), 0);
    }

    #[test]
    fn click_sounds() {
        let quiet = |(_, volume, pitch): Sound| (volume, pitch);
        assert_eq!(quiet(PRESSED), (0.2, 0.6));
        assert_eq!(quiet(RELEASED), (0.2, 0.5));
        assert_eq!(quiet(CHANGED), (0.1, 0.9));
    }

    fn json(path: &str) -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// Setting 1 shows sprite 56 of ss_core.png and 2 shows 57, at rest and pressed.
    #[test]
    fn the_sprite_follows_the_setting() {
        const ASSETS: &str = "content/assets/thaumrust_3";
        let states = json(&format!("{ASSETS}/blockstates/arcane_pressure_plate.json"));
        for (setting, texture) in ALL.into_iter().zip(["all", "1", "2"]) {
            let setting = setting.property();
            assert_eq!(Setting::from_property(setting).property(), setting);
            for (pressed, suffix) in [("false", ""), ("true", "_pressed")] {
                let variant = format!("powered={pressed},setting={setting}");
                let model = states["variants"][&variant]["model"].as_str().unwrap();
                let name = model.strip_prefix("thaumrust_3:block/").unwrap();
                assert!(name.ends_with(suffix), "{variant}: {name}");
                let mut model = json(&format!("{ASSETS}/models/block/{name}.json"));
                // A model without its own faces has its parent's.
                if model["textures"]["up"].is_null() {
                    let parent = model["parent"].as_str().unwrap();
                    let parent = parent.strip_prefix("thaumrust_3:block/").unwrap();
                    model = json(&format!("{ASSETS}/models/block/{parent}.json"));
                }
                let shown = format!("thaumrust_3:block/arcane_pressure_plate_{texture}");
                for face in ["up", "down", "north", "south", "west", "east"] {
                    assert_eq!(model["textures"][face], shown.as_str(), "{variant}: {face}");
                }
            }
        }
    }
}
