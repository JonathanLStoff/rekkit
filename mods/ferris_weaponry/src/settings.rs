use crate::own_name;

pub const TABLE: &str = "weaponmod";

pub const TEXT: &str = "\
# A family that is off has no recipes, no place in the creative tab and no use.
[weaponmod]
spear = true
halberd = true
battleaxe = true
warhammer = true
knife = true
flail = true
javelin = true
musket = true
crossbow = true
blowgun = true
dynamite = true
firerod = true
cannon = true
blunderbuss = true
dummy = true

cannon-block-damage = true
dynamite-block-damage = true
can-throw-knife = true
can-throw-spear = true
";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Switch {
    Spear,
    Halberd,
    Battleaxe,
    Warhammer,
    Knife,
    Flail,
    Javelin,
    Musket,
    Crossbow,
    Blowgun,
    Dynamite,
    FireRod,
    Cannon,
    Blunderbuss,
    Dummy,
    CannonBlockDamage,
    DynamiteBlockDamage,
    CanThrowKnife,
    CanThrowSpear,
}

impl Switch {
    pub const ALL: [Self; 19] = [
        Self::Spear,
        Self::Halberd,
        Self::Battleaxe,
        Self::Warhammer,
        Self::Knife,
        Self::Flail,
        Self::Javelin,
        Self::Musket,
        Self::Crossbow,
        Self::Blowgun,
        Self::Dynamite,
        Self::FireRod,
        Self::Cannon,
        Self::Blunderbuss,
        Self::Dummy,
        Self::CannonBlockDamage,
        Self::DynamiteBlockDamage,
        Self::CanThrowKnife,
        Self::CanThrowSpear,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Spear => "spear",
            Self::Halberd => "halberd",
            Self::Battleaxe => "battleaxe",
            Self::Warhammer => "warhammer",
            Self::Knife => "knife",
            Self::Flail => "flail",
            Self::Javelin => "javelin",
            Self::Musket => "musket",
            Self::Crossbow => "crossbow",
            Self::Blowgun => "blowgun",
            Self::Dynamite => "dynamite",
            Self::FireRod => "firerod",
            Self::Cannon => "cannon",
            Self::Blunderbuss => "blunderbuss",
            Self::Dummy => "dummy",
            Self::CannonBlockDamage => "cannon-block-damage",
            Self::DynamiteBlockDamage => "dynamite-block-damage",
            Self::CanThrowKnife => "can-throw-knife",
            Self::CanThrowSpear => "can-throw-spear",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    on: [bool; Switch::ALL.len()],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            on: [true; Switch::ALL.len()],
        }
    }
}

impl Settings {
    pub fn parse(text: &str) -> (Self, Vec<String>) {
        let mut settings = Self::default();
        let mut problems = Vec::new();
        let mut table = String::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                table = bare(name).to_owned();
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                problems.push(format!("not a setting: {line}"));
                continue;
            };
            let (within, key) = match key.split_once('.') {
                Some((within, key)) if table.is_empty() => (bare(within), bare(key)),
                _ => (table.as_str(), bare(key)),
            };
            if within != TABLE {
                continue;
            }
            let Some(switch) = Switch::ALL.into_iter().find(|s| s.key() == key) else {
                problems.push(format!("no such setting: {key}"));
                continue;
            };
            match value.trim() {
                "true" => settings.set(switch, true),
                "false" => settings.set(switch, false),
                other => {
                    problems.push(format!("{key} is true or false, not {other}: true is used"))
                }
            }
        }
        (settings, problems)
    }

    pub fn on(&self, switch: Switch) -> bool {
        self.on[switch as usize]
    }

    pub fn set(&mut self, switch: Switch, on: bool) {
        self.on[switch as usize] = on;
    }

    pub fn item_on(&self, id: &str) -> bool {
        let Some(name) = own_name(id) else {
            return true;
        };
        let switch = match name {
            "musket_bayonet" => return self.on(Switch::Musket) && self.on(Switch::Knife),
            "gun_stock" => return self.on(Switch::Musket) || self.on(Switch::Blunderbuss),
            "musket" | "musket_round" | "musket_barrel" => Switch::Musket,
            "blunderbuss" | "blunderbuss_shot" | "blunderbuss_barrel" => Switch::Blunderbuss,
            "crossbow" | "crossbow_bolt" => Switch::Crossbow,
            "blowgun" | "poisonous_dart" => Switch::Blowgun,
            "cannon" | "cannon_ball" => Switch::Cannon,
            "javelin" => Switch::Javelin,
            "dynamite" => Switch::Dynamite,
            "fire_rod" => Switch::FireRod,
            "training_dummy" => Switch::Dummy,
            _ => match name.split_once('_') {
                Some((_, "spear")) => Switch::Spear,
                Some((_, "halberd")) => Switch::Halberd,
                Some((_, "battleaxe")) => Switch::Battleaxe,
                Some((_, "warhammer")) => Switch::Warhammer,
                Some((_, "knife")) => Switch::Knife,
                Some((_, "flail")) => Switch::Flail,
                _ => return true,
            },
        };
        self.on(switch)
    }

    pub fn throws_spears(&self) -> bool {
        self.on(Switch::Spear) && self.on(Switch::CanThrowSpear)
    }

    pub fn throws_knives(&self) -> bool {
        self.on(Switch::Knife) && self.on(Switch::CanThrowKnife)
    }
}

fn bare(key: &str) -> &str {
    key.trim().trim_matches(['"', '\''])
}
