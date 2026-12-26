//! Hand tools of IC2: the electric drills, chainsaw and hoe, the treetaps, the insulation cutter and
//! the bronze set (`ItemElectricTool` and its subclasses, `ItemTreetap`, `ItemTreetapElectric`,
//! `ItemToolCutter`, `ItemIC2Pickaxe` and the other bronze items).

/// Chainsaw hit damage when the hit is paid for (`ItemElectricToolChainsaw#a(ur,md,md)`).
const CHAINSAW_HIT: i32 = 9;
/// Damage an insulation cutter takes for adding insulation with rubber (`ItemToolCutter`).
pub const INSULATE_DAMAGE: i32 = 1;
/// Damage an insulation cutter takes for cutting insulation off (`ItemToolCutter#cutInsulationFrom`).
pub const CUT_DAMAGE: i32 = 3;
/// The insulation cutter's max damage (`ItemToolCutter` constructor).
pub const CUTTER_MAX_DAMAGE: i32 = 512;
/// Max damage of the bronze tools (`IC2_BRONZE` material, IC2.java:449).
const BRONZE_DURABILITY: i32 = 350;
/// Max damage of the treetap: 16 uses (`ItemTreetap` constructor).
const TREETAP_DURABILITY: i32 = 16;
/// Dig speed of the bronze pickaxe, axe and spade (IC2.java:547-556).
const BRONZE_SPEED: f32 = 5.0;
/// Damage of the bronze sword (IC2.java:553).
const BRONZE_SWORD_DAMAGE: i32 = 7;

/// The block class a tool digs like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digs {
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
    /// The tool's own block list (`mineableBlocks`), or a material it always digs.
    Listed,
}

/// The hand tools of this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    MiningDrill,
    DiamondDrill,
    Chainsaw,
    ElectricHoe,
    ElectricTreetap,
    Treetap,
    InsulationCutter,
    BronzePickaxe,
    BronzeAxe,
    BronzeShovel,
    BronzeSword,
    BronzeHoe,
}

impl Tool {
    /// The tool of an item id (`inrustrialcraft_2:<name>`).
    pub fn from_id(item_id: &str) -> Option<Tool> {
        let name = item_id.strip_prefix("inrustrialcraft_2:")?;
        Some(match name {
            "mining_drill" => Tool::MiningDrill,
            "diamond_drill" => Tool::DiamondDrill,
            "chainsaw" => Tool::Chainsaw,
            "electric_hoe" => Tool::ElectricHoe,
            "electric_treetap" => Tool::ElectricTreetap,
            "treetap" => Tool::Treetap,
            "insulation_cutter" => Tool::InsulationCutter,
            "bronze_pickaxe" => Tool::BronzePickaxe,
            "bronze_axe" => Tool::BronzeAxe,
            "bronze_shovel" => Tool::BronzeShovel,
            "bronze_sword" => Tool::BronzeSword,
            "bronze_hoe" => Tool::BronzeHoe,
            _ => return None,
        })
    }

    /// EU per use: a drill's block break (`operationEnergyCost`), a hoe's start of a break, a
    /// chainsaw's paid hit or shear, an electric treetap's tap. 0 for the tools that use no EU.
    pub fn cost(self) -> i32 {
        match self {
            Tool::MiningDrill | Tool::ElectricHoe | Tool::ElectricTreetap => 50,
            Tool::DiamondDrill => 80,
            Tool::Chainsaw => 100,
            _ => 0,
        }
    }

    /// The block class the tool digs like, or None for a tool that digs nothing.
    pub fn digs(self) -> Option<Digs> {
        match self {
            Tool::MiningDrill | Tool::DiamondDrill | Tool::Chainsaw | Tool::ElectricHoe => {
                Some(Digs::Listed)
            }
            Tool::BronzePickaxe => Some(Digs::Pickaxe),
            Tool::BronzeAxe => Some(Digs::Axe),
            Tool::BronzeShovel => Some(Digs::Shovel),
            Tool::BronzeHoe => Some(Digs::Hoe),
            _ => None,
        }
    }

    /// The efficiency the tool sets (`efficiency` / `a`); None when it sets none.
    pub fn efficiency(self) -> Option<f32> {
        match self {
            Tool::MiningDrill => Some(8.0),
            Tool::DiamondDrill => Some(16.0),
            Tool::Chainsaw => Some(12.0),
            Tool::ElectricHoe => Some(16.0),
            Tool::BronzePickaxe | Tool::BronzeAxe | Tool::BronzeShovel => Some(BRONZE_SPEED),
            _ => None,
        }
    }

    /// `ItemElectricTool#getStrVsBlock`: the dig speed on one block. `powered` is whether the charge
    /// covers `cost()` (an empty tool is not powered); `effective` is whether the tool digs the block
    /// (its list or material, or the vanilla class for bronze). Otherwise 1.0.
    pub fn dig_speed(self, powered: bool, effective: bool) -> f32 {
        match self.efficiency() {
            Some(speed) if powered && effective => speed,
            _ => 1.0,
        }
    }

    /// `ItemElectricTool#a(ur,int,int,int,int,md)`: EU for breaking a block of `hardness`; a block of
    /// hardness 0 costs nothing.
    pub fn break_cost(self, hardness: f32) -> i32 {
        if hardness == 0.0 {
            0
        } else {
            self.cost()
        }
    }

    /// The damage a hit deals: the chainsaw's 9 when `paid` (the hook spent `cost()` on a player's
    /// hit), else 0; the bronze sword's 7. None: the vanilla base, not read.
    pub fn hit_damage(self, paid: bool) -> Option<i32> {
        match self {
            Tool::Chainsaw => Some(if paid { CHAINSAW_HIT } else { 0 }),
            Tool::BronzeSword => Some(BRONZE_SWORD_DAMAGE),
            _ => None,
        }
    }

    /// Max damage (uses before the item breaks). None for the electric tools, whose store is the charge.
    pub fn durability(self) -> Option<i32> {
        match self {
            Tool::Treetap => Some(TREETAP_DURABILITY),
            Tool::InsulationCutter => Some(CUTTER_MAX_DAMAGE),
            Tool::BronzePickaxe
            | Tool::BronzeAxe
            | Tool::BronzeShovel
            | Tool::BronzeSword
            | Tool::BronzeHoe => Some(BRONZE_DURABILITY),
            _ => None,
        }
    }

    /// The sound of a use on a block (`Tools/...`). None: no sound per use (the chainsaw is
    /// `chainsaw_use_sound`, the drill `drill_sound_due`).
    pub fn use_sound(self) -> Option<&'static str> {
        match self {
            Tool::Treetap | Tool::ElectricTreetap => Some("Tools/Treetap.ogg"),
            Tool::InsulationCutter => Some("Tools/InsulationCutters.ogg"),
            _ => None,
        }
    }
}

/// `ItemElectricToolDrill`: a random drill sound every 4 dig-speed calls (cosmetic). `calls` is the
/// hook's count of calls.
pub fn drill_sound_due(calls: u32) -> bool {
    calls.is_multiple_of(4)
}

/// `ItemElectricToolChainsaw` use sound: one of two clips, picked with `rng(2)`.
pub fn chainsaw_use_sound(rng: &mut dyn FnMut(u32) -> u32) -> &'static str {
    if rng(2) == 0 {
        "Tools/Chainsaw/ChainsawUseOne.ogg"
    } else {
        "Tools/Chainsaw/ChainsawUseTwo.ogg"
    }
}

/// What one tap on a rubber wood face does (`ItemTreetap#attemptExtract`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tap {
    /// The log's new metadata, when it changes.
    pub meta: Option<u8>,
    /// Resin items to eject from the face.
    pub ejected: u32,
    /// Resin items to add to the caller's list.
    pub listed: u32,
    /// The tap hit: always on a dry hole, on the drop roll for a wet one.
    pub hit: bool,
}

/// `ItemToolCutter#damageCutter`: adds `amount` damage. Past `CUTTER_MAX_DAMAGE` the stack loses one
/// (clamped at 0) and the damage resets to 0. Returns (damage, stack).
pub fn damage_cutter(damage: i32, stack: i32, amount: i32) -> (i32, i32) {
    let next = damage + amount;
    if next > CUTTER_MAX_DAMAGE {
        (0, (stack - 1).max(0))
    } else {
        (next, stack)
    }
}
