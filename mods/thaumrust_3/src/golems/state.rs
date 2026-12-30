//! Golem kinds, cores and accessories, the numbers that follow from them, and the saved state.
//!
//! `EntityGolemBase`, `EntityGolemWarrior`, their worker classes and `ItemGolemPlacer`. Pure: the
//! engine glue applies the numbers to the entity and stores [`GolemState::encode`]'s text.

use rekkit_core::grid::BlockPos;
use rekkit_core::inventory::ItemStack;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

/// Ticks between two heals of a worker; the guardian's is [`GUARDIAN_REGEN_INTERVAL`].
pub const REGEN_INTERVAL: u32 = 200;
pub const GUARDIAN_REGEN_INTERVAL: u32 = 100;
/// Vis one heal takes from the closest aura node, and the health it gives.
pub const REGEN_VIS: u32 = 2;
pub const REGEN_HEALTH: u32 = 1;
/// Squared distance from home at which a golem is put back beside it (48 blocks).
pub const TELEPORT_DISTANCE_SQ: f64 = 2304.0;
/// Health a cookie gives.
pub const COOKIE_HEALTH: u32 = 5;
/// The "any marker" colour.
pub const ANY_COLOR: i8 = -1;
/// Most armour a guardian can have.
pub const MAX_ARMOR: u32 = 20;
/// Ticks between two melee hits of the guardian.
pub const MELEE_INTERVAL: u32 = 20;
/// Ticks between two darts and how far they are shot, whatever the core.
pub const DART_INTERVAL: u32 = 30;
pub const DART_RANGE: f32 = 12.0;
pub const DART_SPEED: f32 = 1.6;
/// Ticks a victim counts as hit by a player after a hit from a guardian with a Visor.
pub const VISOR_PLAYER_HIT_TICKS: u32 = 60;

/// The eight golems, in the order of the placer item's damage value / 16.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GolemKind {
    Wood,
    Clay,
    Stone,
    Tallow,
    Straw,
    AdvancedClay,
    AdvancedStone,
    IronGuardian,
}

impl GolemKind {
    pub const ALL: [Self; 8] = [
        Self::Wood,
        Self::Clay,
        Self::Stone,
        Self::Tallow,
        Self::Straw,
        Self::AdvancedClay,
        Self::AdvancedStone,
        Self::IronGuardian,
    ];

    /// The entity's name in the mod's namespace.
    pub const fn entity_name(self) -> &'static str {
        match self {
            Self::Wood => "wood_golem",
            Self::Clay => "clay_golem",
            Self::Stone => "stone_golem",
            Self::Tallow => "tallow_golem",
            Self::Straw => "straw_golem",
            Self::AdvancedClay => "advanced_clay_golem",
            Self::AdvancedStone => "advanced_stone_golem",
            Self::IronGuardian => "iron_golem_guardian",
        }
    }

    /// The placer item's name in the mod's namespace.
    pub const fn placer_name(self) -> &'static str {
        match self {
            Self::Wood => "wood_golem_worker",
            Self::Clay => "clay_golem_worker",
            Self::Stone => "stone_golem_worker",
            Self::Tallow => "tallow_golem_worker",
            Self::Straw => "straw_golem_worker",
            Self::AdvancedClay => "advanced_clay_golem_worker",
            Self::AdvancedStone => "advanced_stone_golem_worker",
            Self::IronGuardian => "iron_golem_guardian",
        }
    }

    pub fn from_entity_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.entity_name() == name)
    }

    pub fn from_placer_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.placer_name() == name)
    }

    pub fn is_guardian(self) -> bool {
        self == Self::IronGuardian
    }

    /// The original's screen number; the straw golem has no screen.
    pub const fn screen(self) -> Option<u8> {
        match self {
            Self::Clay => Some(0),
            Self::Wood => Some(1),
            Self::Stone => Some(2),
            Self::Tallow => Some(3),
            Self::AdvancedClay => Some(4),
            Self::AdvancedStone => Some(5),
            Self::IronGuardian => Some(6),
            Self::Straw => None,
        }
    }

    /// The cores its placer comes with in the creative tab.
    pub fn creative_cores(self) -> Vec<Core> {
        Core::ALL
            .into_iter()
            .filter(|&core| match self {
                Self::Tallow => core != Core::Intelligence,
                Self::Straw => core != Core::Strength,
                Self::AdvancedClay | Self::AdvancedStone => core == Core::Basic,
                _ => true,
            })
            .collect()
    }

    /// Slots of its filter or work inventory, usable or not.
    pub const fn slots(self) -> usize {
        match self {
            Self::Wood => 2,
            Self::Clay | Self::Stone => 3,
            Self::Tallow => 1,
            Self::AdvancedClay | Self::AdvancedStone => 6,
            Self::Straw | Self::IronGuardian => 0,
        }
    }

    /// Slots in use with this core: the plain workers need the intelligence core for all of them.
    pub fn active_slots(self, core: Core) -> usize {
        match (self, core) {
            (Self::Wood, Core::Intelligence) => 2,
            (Self::Wood, _) => 0,
            (Self::Clay | Self::Stone, Core::Intelligence) => 3,
            (Self::Clay | Self::Stone, _) => 1,
            _ => self.slots(),
        }
    }

    /// Whether each filter slot has a marker colour of its own.
    pub const fn has_slot_colors(self) -> bool {
        matches!(self, Self::AdvancedClay | Self::AdvancedStone)
    }

    /// Whether it has the "any amount" toggle.
    pub const fn has_toggle(self) -> bool {
        matches!(self, Self::Clay | Self::AdvancedClay)
    }

    const fn base_health(self) -> u32 {
        match self {
            Self::Wood | Self::Tallow => 10,
            Self::Straw => 8,
            Self::Clay | Self::Stone | Self::AdvancedClay | Self::AdvancedStone => 15,
            Self::IronGuardian => 40,
        }
    }
}

/// The animation core (`GolemType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Core {
    #[default]
    Basic = 0,
    Speed = 1,
    Intelligence = 2,
    Perception = 3,
    Strength = 4,
}

impl Core {
    pub const ALL: [Self; 5] = [
        Self::Basic,
        Self::Speed,
        Self::Intelligence,
        Self::Perception,
        Self::Strength,
    ];

    /// A saved number; one the original never writes acts as the basic core does.
    pub fn from_number(n: i16) -> Self {
        Self::ALL
            .into_iter()
            .find(|&c| c as i16 == n)
            .unwrap_or_default()
    }

    /// The placer's tooltip line.
    pub const fn tooltip(self) -> Option<&'static str> {
        match self {
            Self::Basic => None,
            Self::Speed => Some("Fast"),
            Self::Intelligence => Some("Smart"),
            Self::Perception => Some("Perceptive"),
            Self::Strength => Some("Strong"),
        }
    }

    /// Items carried at once.
    pub const fn max_carried(self) -> u32 {
        match self {
            Self::Strength => 32,
            _ => 16,
        }
    }
}

/// An accessory, in the order the placer's tooltip lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Accessory {
    TopHat,
    Spectacles,
    Bowtie,
    Fez,
    DartLauncher,
    Visor,
    IronPlating,
}

impl Accessory {
    pub const ALL: [Self; 7] = [
        Self::TopHat,
        Self::Spectacles,
        Self::Bowtie,
        Self::Fez,
        Self::DartLauncher,
        Self::Visor,
        Self::IronPlating,
    ];

    /// Its letter in the saved `Decoration` text.
    pub const fn letter(self) -> char {
        match self {
            Self::TopHat => 'H',
            Self::Spectacles => 'G',
            Self::Bowtie => 'B',
            Self::Fez => 'F',
            Self::DartLauncher => 'R',
            Self::Visor => 'V',
            Self::IronPlating => 'P',
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::TopHat => "Top Hat",
            Self::Spectacles => "Spectacles",
            Self::Bowtie => "Bowtie",
            Self::Fez => "Fez",
            Self::DartLauncher => "Dart Launcher",
            Self::Visor => "Visor",
            Self::IronPlating => "Iron Plating",
        }
    }

    /// The item's name in the mod's namespace.
    pub const fn item_name(self) -> &'static str {
        match self {
            Self::TopHat => "golem_top_hat",
            Self::Spectacles => "golem_spectacles",
            Self::Bowtie => "golem_bowtie",
            Self::Fez => "golem_fez",
            Self::DartLauncher => "golem_dart_launcher",
            Self::Visor => "golem_visor",
            Self::IronPlating => "golem_iron_plating",
        }
    }

    pub fn from_item_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.item_name() == name)
    }

    /// The accessory that cannot be worn with it.
    pub const fn rival(self) -> Option<Self> {
        match self {
            Self::TopHat => Some(Self::Fez),
            Self::Fez => Some(Self::TopHat),
            Self::Spectacles => Some(Self::Visor),
            Self::Visor => Some(Self::Spectacles),
            Self::Bowtie => Some(Self::IronPlating),
            Self::IronPlating => Some(Self::Bowtie),
            Self::DartLauncher => None,
        }
    }

    pub const fn guardian_only(self) -> bool {
        matches!(self, Self::DartLauncher | Self::Visor | Self::IronPlating)
    }
}

/// The accessories worn, in the order they were fitted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Accessories(Vec<Accessory>);

impl Accessories {
    /// Reads the saved letters; unknown and repeated ones are dropped.
    pub fn from_letters(letters: &str) -> Self {
        let mut worn = Vec::new();
        for c in letters.chars() {
            if let Some(a) = Accessory::ALL.into_iter().find(|a| a.letter() == c) {
                if !worn.contains(&a) {
                    worn.push(a);
                }
            }
        }
        Self(worn)
    }

    pub fn letters(&self) -> String {
        self.0.iter().map(|a| a.letter()).collect()
    }

    pub fn has(&self, accessory: Accessory) -> bool {
        self.0.contains(&accessory)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Fits one on a golem of this kind; false (and nothing used up) when it does not go on.
    pub fn fit(&mut self, kind: GolemKind, accessory: Accessory) -> bool {
        if (accessory.guardian_only() && !kind.is_guardian())
            || self.has(accessory)
            || accessory.rival().is_some_and(|r| self.has(r))
        {
            return false;
        }
        self.0.push(accessory);
        true
    }
}

/// The placer item's tooltip lines; the accessories are in dark green.
pub fn placer_tooltip(core: Core, accessories: &Accessories) -> Vec<String> {
    let mut lines: Vec<String> = core.tooltip().map(String::from).into_iter().collect();
    if !accessories.is_empty() {
        let names: Vec<_> = Accessory::ALL
            .into_iter()
            .filter(|&a| accessories.has(a))
            .map(Accessory::name)
            .collect();
        lines.push(format!("\u{a7}2{}", names.join(" ")));
    }
    lines
}

/// Marker colour after one click: -1 (any), then 0 to 15, round again.
pub fn cycle_color(color: i8, forward: bool) -> i8 {
    match (color, forward) {
        (15, true) => ANY_COLOR,
        (ANY_COLOR, false) => 15,
        (c, true) => c + 1,
        (c, false) => c - 1,
    }
}

/// Ticks of Speed I after a cookie: three helpings of 600, each added to what is left while that
/// is under 2400. A shorter effect never replaces a longer one.
pub fn cookie_speed_ticks(left: u32) -> u32 {
    (0..3).fold(left, |left, _| {
        let helping = if left < 2400 { 600 + left } else { 600 };
        left.max(helping)
    })
}

/// The guardian's four target switches (the bits of `Targets`), in the screen's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetSwitch {
    Hostiles = 1,
    Animals = 2,
    Players = 4,
    Creepers = 8,
}

impl TargetSwitch {
    pub const ALL: [Self; 4] = [Self::Hostiles, Self::Animals, Self::Players, Self::Creepers];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Targets(u8);

impl Default for Targets {
    fn default() -> Self {
        Self(TargetSwitch::Hostiles as u8)
    }
}

impl Targets {
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits & 15)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn has(self, switch: TargetSwitch) -> bool {
        self.0 & switch as u8 != 0
    }
}

/// What a tallow golem works at (`TallowType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TallowJob {
    #[default]
    Crucible = 0,
    Alembic = 1,
}

/// Why a saved golem could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Written by a newer mod.
    Version(u32),
    Malformed(String),
}

/// Everything saved about a golem apart from what every living entity saves.
#[derive(Debug, Clone, PartialEq)]
pub struct GolemState {
    pub kind: GolemKind,
    pub core: Core,
    pub accessories: Accessories,
    pub home: BlockPos,
    /// The side of its container that was clicked.
    pub home_facing: Direction,
    /// Marker colour it works with, -1 for any.
    pub color: i8,
    pub carried: Option<ItemStack>,
    pub owner: String,
    /// "Any amount" instead of the filter's amounts.
    pub toggle: bool,
    pub tallow_job: TallowJob,
    filter: Vec<Option<ItemStack>>,
    slot_colors: [i8; 6],
    targets: Targets,
}

impl GolemState {
    /// A golem just placed: any colour, nothing carried, hostiles only.
    pub fn new(kind: GolemKind, core: Core, home: BlockPos, home_facing: Direction) -> Self {
        Self {
            kind,
            core,
            accessories: Accessories::default(),
            home,
            home_facing,
            color: ANY_COLOR,
            carried: None,
            owner: String::new(),
            toggle: false,
            tallow_job: TallowJob::default(),
            filter: vec![None; kind.slots()],
            slot_colors: [ANY_COLOR; 6],
            targets: Targets::default(),
        }
    }

    fn wears(&self, accessory: Accessory) -> bool {
        self.accessories.has(accessory)
    }

    /// The block it was placed on, its home container.
    pub fn home_container(&self) -> BlockPos {
        self.home.offset(self.home_facing.opposite())
    }

    pub fn max_health(&self) -> u32 {
        let hat = match (self.wears(Accessory::TopHat), self.kind) {
            (false, _) => 0,
            (true, GolemKind::IronGuardian) => 10,
            (true, _) => 5,
        };
        self.kind.base_health() + hat
    }

    /// The original's movement speed.
    pub fn speed(&self) -> f32 {
        let mut speed = if self.core == Core::Speed { 0.36 } else { 0.28 };
        if self.wears(Accessory::Bowtie) {
            speed *= 1.1;
        }
        if self.wears(Accessory::IronPlating) {
            speed *= 0.88;
        }
        speed
    }

    fn reach(&self, plain: f32, perceptive: f32) -> f32 {
        let reach = if self.core == Core::Perception {
            perceptive
        } else {
            plain
        };
        if self.wears(Accessory::Spectacles) {
            reach * 1.2
        } else {
            reach
        }
    }

    /// Work range from home, in blocks.
    pub fn range(&self) -> f32 {
        self.reach(16.0, 24.0)
    }

    /// How far it looks for dropped items, in whole blocks.
    pub fn item_search_range(&self) -> u32 {
        self.reach(10.0, 16.0) as u32
    }

    /// Armour points; workers have none of their own.
    pub fn armor(&self) -> u32 {
        if !self.kind.is_guardian() {
            return 0;
        }
        let visor = u32::from(self.wears(Accessory::Visor));
        let plating = 4 * u32::from(self.wears(Accessory::IronPlating));
        (8 + visor + plating).min(MAX_ARMOR)
    }

    /// The guardian's melee damage, before potions and enchantments.
    pub fn melee_damage(&self) -> u32 {
        if self.core == Core::Strength { 6 } else { 4 }
    }

    /// Damage set on a dart.
    pub fn dart_damage(&self) -> f32 {
        self.melee_damage() as f32 * 0.4
    }

    pub fn dart_spread(&self) -> f32 {
        if self.core == Core::Perception {
            3.5
        } else {
            7.0
        }
    }

    /// Ticks between two heals.
    pub fn regen_interval(&self) -> u32 {
        let ticks = if self.kind.is_guardian() {
            GUARDIAN_REGEN_INTERVAL
        } else {
            REGEN_INTERVAL
        };
        if self.wears(Accessory::Fez) {
            ticks / 2
        } else {
            ticks
        }
    }

    /// How many more items it can take on top of what it carries.
    pub fn carry_space(&self) -> u32 {
        let max = self.core.max_carried();
        match &self.carried {
            None => max,
            Some(held) => max.min(held.max_stack_size).saturating_sub(held.count),
        }
    }

    /// Fits an accessory; true when one is used up.
    pub fn fit(&mut self, accessory: Accessory) -> bool {
        self.accessories.fit(self.kind, accessory)
    }

    /// Most items a filter or work slot holds.
    pub fn slot_limit(&self) -> u32 {
        match (self.kind, self.tallow_job) {
            (GolemKind::Clay | GolemKind::AdvancedClay, _) => 64,
            (GolemKind::Tallow, TallowJob::Alembic) => self.core.max_carried(),
            _ => 1,
        }
    }

    /// The slots in use, in order.
    pub fn filter(&self) -> &[Option<ItemStack>] {
        &self.filter[..self.kind.active_slots(self.core)]
    }

    /// Sets a slot, cutting the stack to the slot's limit; false for a slot it does not have now.
    pub fn set_filter(&mut self, slot: usize, stack: Option<ItemStack>) -> bool {
        if slot >= self.kind.active_slots(self.core) {
            return false;
        }
        let limit = self.slot_limit();
        self.filter[slot] = stack.filter(|s| s.count > 0).map(|mut s| {
            s.count = s.count.min(limit).min(s.max_stack_size);
            s
        });
        true
    }

    /// The marker colour of a filter slot: its own on an advanced golem, else the golem's.
    pub fn slot_color(&self, slot: usize) -> i8 {
        if self.kind.has_slot_colors() {
            self.slot_colors.get(slot).copied().unwrap_or(ANY_COLOR)
        } else {
            self.color
        }
    }

    pub fn cycle_color(&mut self, forward: bool) {
        self.color = cycle_color(self.color, forward);
    }

    pub fn cycle_slot_color(&mut self, slot: usize, forward: bool) {
        if self.kind.has_slot_colors() {
            if let Some(color) = self.slot_colors.get_mut(slot) {
                *color = cycle_color(*color, forward);
            }
        }
    }

    /// Flips "any amount" on the golems that have it.
    pub fn flip_toggle(&mut self) {
        self.toggle ^= self.kind.has_toggle();
    }

    /// The switches in force: without the intelligence core it attacks hostiles only.
    pub fn targets(&self) -> Targets {
        if self.core == Core::Intelligence {
            self.targets
        } else {
            Targets::default()
        }
    }

    /// Flips a target switch, which only a guardian with the intelligence core shows. Players go on only where
    /// the server lets players fight (`pvp`), and off anywhere.
    pub fn flip_target(&mut self, switch: TargetSwitch, pvp: bool) {
        let refused = switch == TargetSwitch::Players && !pvp && !self.targets.has(switch);
        if self.kind.is_guardian() && self.core == Core::Intelligence && !refused {
            self.targets.0 ^= switch as u8;
        }
    }

    /// Empties the golem for its death: its slots, then the carried stack. Its accessories stay.
    pub fn take_drops(&mut self) -> Vec<ItemStack> {
        self.filter
            .iter_mut()
            .filter_map(Option::take)
            .chain(self.carried.take())
            .collect()
    }

    /// The saved text, under the original's keys and with a version.
    pub fn encode(&self) -> String {
        let watched = self.filter.iter().enumerate().filter_map(|(slot, stack)| {
            let stack = stack.clone()?;
            Some(SavedSlot { slot, stack })
        });
        let saved = Saved {
            version: VERSION,
            home_x: self.home.0,
            home_y: self.home.1,
            home_z: self.home.2,
            home_facing: self.home_facing as u8,
            color: self.color.into(),
            golem_type: self.core as i16,
            decoration: self.accessories.letters(),
            carried: self.carried.clone(),
            owner: self.owner.clone(),
            watched: watched.collect(),
            toggle: self.toggle,
            colors: self.slot_colors.to_vec(),
            tallow_type: self.tallow_job as i16,
            targets: self.targets.bits(),
        };
        serde_json::to_string(&saved).expect("plain numbers, texts and stacks always serialize")
    }

    /// Reads [`GolemState::encode`]'s text for a golem of this kind. Missing keys and values out
    /// of range become the defaults of a new golem.
    pub fn decode(kind: GolemKind, text: &str) -> Result<Self, DecodeError> {
        let malformed = |e: serde_json::Error| DecodeError::Malformed(e.to_string());
        // The version first: a newer payload may not have this shape at all.
        let header: Header = serde_json::from_str(text).map_err(malformed)?;
        if header.version > VERSION {
            return Err(DecodeError::Version(header.version));
        }
        let saved: Saved = serde_json::from_str(text).map_err(malformed)?;

        let mut state = Self::new(
            kind,
            Core::from_number(saved.golem_type),
            BlockPos::new(saved.home_x, saved.home_y, saved.home_z),
            Direction::ALL
                .get(usize::from(saved.home_facing))
                .copied()
                .unwrap_or(Direction::Up),
        );
        state.accessories = Accessories::from_letters(&saved.decoration);
        state.color = known_color(saved.color);
        state.carried = saved.carried.filter(|s| s.count > 0);
        state.owner = saved.owner;
        state.toggle = saved.toggle && kind.has_toggle();
        state.tallow_job = if saved.tallow_type == TallowJob::Alembic as i16 {
            TallowJob::Alembic
        } else {
            TallowJob::Crucible
        };
        state.targets = Targets::from_bits(saved.targets);
        for (color, saved) in state.slot_colors.iter_mut().zip(saved.colors) {
            *color = known_color(saved.into());
        }
        // As in the original, slots the present core does not use keep what they hold.
        for SavedSlot { slot, stack } in saved.watched {
            if let Some(place) = state.filter.get_mut(slot) {
                *place = Some(stack).filter(|s| s.count > 0);
            }
        }
        Ok(state)
    }
}

fn known_color(color: i16) -> i8 {
    match i8::try_from(color) {
        Ok(c @ 0..=15) => c,
        _ => ANY_COLOR,
    }
}

const VERSION: u32 = 1;

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "Version", default)]
    version: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct Saved {
    version: u32,
    home_x: i32,
    home_y: i32,
    home_z: i32,
    home_facing: u8,
    color: i16,
    golem_type: i16,
    decoration: String,
    #[serde(rename = "ItemCarried")]
    carried: Option<ItemStack>,
    owner: String,
    watched: Vec<SavedSlot>,
    #[serde(rename = "toggle")]
    toggle: bool,
    #[serde(rename = "colors")]
    colors: Vec<i8>,
    tallow_type: i16,
    targets: u8,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            version: VERSION,
            home_x: 0,
            home_y: 0,
            home_z: 0,
            home_facing: Direction::Up as u8,
            color: ANY_COLOR.into(),
            golem_type: 0,
            decoration: String::new(),
            carried: None,
            owner: String::new(),
            watched: Vec::new(),
            toggle: false,
            colors: Vec::new(),
            tallow_type: 0,
            targets: Targets::default().bits(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SavedSlot {
    #[serde(rename = "Slot")]
    slot: usize,
    #[serde(flatten)]
    stack: ItemStack,
}

#[cfg(test)]
mod tests {
    use super::*;
    use Accessory::*;
    use GolemKind::*;

    fn golem(kind: GolemKind, core: Core, letters: &str) -> GolemState {
        let mut g = GolemState::new(kind, core, BlockPos::new(1, 64, -3), Direction::Up);
        g.accessories = Accessories::from_letters(letters);
        g
    }

    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} is not {b}");
    }

    #[test]
    fn health_of_each_kind_bare_and_with_a_top_hat() {
        for (kind, bare, hat) in [
            (Wood, 10, 15),
            (Clay, 15, 20),
            (AdvancedClay, 15, 20),
            (Stone, 15, 20),
            (AdvancedStone, 15, 20),
            (Straw, 8, 13),
            (Tallow, 10, 15),
            (IronGuardian, 40, 50),
        ] {
            assert_eq!(golem(kind, Core::Basic, "").max_health(), bare, "{kind:?}");
            assert_eq!(golem(kind, Core::Basic, "H").max_health(), hat, "{kind:?}");
            assert_eq!(golem(kind, Core::Basic, "F").max_health(), bare, "{kind:?}");
        }
    }

    #[test]
    fn speed_from_core_bowtie_and_plating() {
        near(golem(Wood, Core::Basic, "").speed(), 0.28);
        near(golem(Wood, Core::Speed, "").speed(), 0.36);
        near(golem(Wood, Core::Basic, "B").speed(), 0.308);
        near(golem(Wood, Core::Speed, "B").speed(), 0.396);
        near(golem(IronGuardian, Core::Basic, "P").speed(), 0.2464);
        near(golem(IronGuardian, Core::Speed, "P").speed(), 0.3168);
    }

    #[test]
    fn ranges_from_core_and_spectacles() {
        for (core, letters, range, items) in [
            (Core::Basic, "", 16.0, 10),
            (Core::Basic, "G", 19.2, 12),
            (Core::Perception, "", 24.0, 16),
            (Core::Perception, "G", 28.8, 19),
        ] {
            let g = golem(Wood, core, letters);
            near(g.range(), range);
            assert_eq!(g.item_search_range(), items);
        }
    }

    #[test]
    fn armor_and_damage_of_the_guardian() {
        assert_eq!(golem(Wood, Core::Basic, "H").armor(), 0);
        for (letters, armor) in [("", 8), ("V", 9), ("P", 12), ("HVP", 13)] {
            assert_eq!(golem(IronGuardian, Core::Basic, letters).armor(), armor);
        }
        let plain = golem(IronGuardian, Core::Basic, "R");
        let strong = golem(IronGuardian, Core::Strength, "R");
        assert_eq!((plain.melee_damage(), strong.melee_damage()), (4, 6));
        near(plain.dart_damage(), 1.6);
        near(strong.dart_damage(), 2.4);
        near(plain.dart_spread(), 7.0);
        near(
            golem(IronGuardian, Core::Perception, "R").dart_spread(),
            3.5,
        );
    }

    #[test]
    fn healing_interval_is_halved_by_the_fez() {
        assert_eq!(golem(Clay, Core::Basic, "").regen_interval(), 200);
        assert_eq!(golem(Clay, Core::Basic, "F").regen_interval(), 100);
        assert_eq!(golem(IronGuardian, Core::Basic, "").regen_interval(), 100);
        assert_eq!(golem(IronGuardian, Core::Basic, "F").regen_interval(), 50);
    }

    #[test]
    fn carry_space_is_capped_by_the_core_and_the_stack() {
        for core in Core::ALL {
            let max = if core == Core::Strength { 32 } else { 16 };
            let mut g = golem(Stone, core, "");
            assert_eq!(g.carry_space(), max);
            g.carried = Some(ItemStack::new("minecraft:stone", 10));
            assert_eq!(g.carry_space(), max - 10);
            g.carried = Some(ItemStack::new("minecraft:egg", 10).with_max_stack(16));
            assert_eq!(g.carry_space(), 6);
            g.carried = Some(ItemStack::new("minecraft:stone", 40));
            assert_eq!(g.carry_space(), 0);
        }
    }

    #[test]
    fn accessories_exclude_each_other_in_pairs() {
        let pairs = [(TopHat, Fez), (Spectacles, Visor), (Bowtie, IronPlating)];
        for first in Accessory::ALL {
            for second in Accessory::ALL {
                let mut worn = Accessories::default();
                assert!(worn.fit(IronGuardian, first));
                let clash = first == second
                    || pairs.contains(&(first, second))
                    || pairs.contains(&(second, first));
                assert_eq!(worn.fit(IronGuardian, second), !clash);
            }
        }
    }

    #[test]
    fn workers_take_only_their_four_accessories() {
        for kind in GolemKind::ALL {
            for a in Accessory::ALL {
                let guardians = matches!(a, DartLauncher | Visor | IronPlating);
                let fits = golem(kind, Core::Basic, "").fit(a);
                assert_eq!(fits, kind == IronGuardian || !guardians, "{kind:?} {a:?}");
            }
        }
    }

    #[test]
    fn names_go_both_ways() {
        for kind in GolemKind::ALL {
            assert_eq!(GolemKind::from_entity_name(kind.entity_name()), Some(kind));
            assert_eq!(GolemKind::from_placer_name(kind.placer_name()), Some(kind));
        }
        for a in Accessory::ALL {
            assert_eq!(Accessory::from_item_name(a.item_name()), Some(a));
        }
        assert_eq!(Straw.screen(), None);
        assert_eq!(IronGuardian.screen(), Some(6));
    }

    #[test]
    fn creative_cores_follow_the_original_tab() {
        let counts = GolemKind::ALL.map(|k| k.creative_cores().len());
        assert_eq!(counts, [5, 5, 5, 4, 4, 1, 1, 5]);
        assert!(!Tallow.creative_cores().contains(&Core::Intelligence));
        assert!(!Straw.creative_cores().contains(&Core::Strength));
    }

    #[test]
    fn placer_tooltip_names_core_and_accessories() {
        let none = Accessories::default();
        let lines = Core::ALL.map(|c| placer_tooltip(c, &none).join("|"));
        assert_eq!(lines, ["", "Fast", "Smart", "Perceptive", "Strong"]);
        assert_eq!(
            placer_tooltip(Core::Strength, &Accessories::from_letters("PVRH")),
            ["Strong", "\u{a7}2Top Hat Dart Launcher Visor Iron Plating"]
        );
        assert_eq!(
            placer_tooltip(Core::Basic, &Accessories::from_letters("FBG")),
            ["\u{a7}2Spectacles Bowtie Fez"]
        );
    }

    #[test]
    fn cookie_adds_three_helpings_of_speed() {
        assert_eq!(cookie_speed_ticks(0), 1800);
        assert_eq!(cookie_speed_ticks(500), 2300);
        assert_eq!(cookie_speed_ticks(1800), 2400);
        assert_eq!(cookie_speed_ticks(2399), 2999);
        assert_eq!(cookie_speed_ticks(2400), 2400);
    }

    #[test]
    fn colors_go_round_through_any() {
        let mut g = golem(Clay, Core::Basic, "");
        let mut seen = Vec::new();
        for _ in 0..17 {
            g.cycle_color(true);
            seen.push(g.color);
        }
        assert_eq!(seen, (0..=15).chain([-1]).collect::<Vec<_>>());
        g.cycle_color(false);
        assert_eq!((g.color, g.slot_color(0)), (15, 15));

        let mut g = golem(AdvancedStone, Core::Basic, "");
        g.cycle_slot_color(2, true);
        g.cycle_slot_color(5, false);
        g.cycle_slot_color(6, true);
        let colors: Vec<_> = (0..6).map(|s| g.slot_color(s)).collect();
        assert_eq!(colors, [-1, -1, 0, -1, -1, 15]);
    }

    #[test]
    fn filter_slots_and_limits_of_each_kind() {
        for (kind, plain, smart, limit) in [
            (Wood, 0, 2, 1),
            (Clay, 1, 3, 64),
            (Stone, 1, 3, 1),
            (AdvancedClay, 6, 6, 64),
            (AdvancedStone, 6, 6, 1),
            (Straw, 0, 0, 1),
            (Tallow, 1, 1, 1),
            (IronGuardian, 0, 0, 1),
        ] {
            for (core, slots) in [(Core::Basic, plain), (Core::Intelligence, smart)] {
                let mut g = golem(kind, core, "");
                assert_eq!(g.filter().len(), slots, "{kind:?}");
                let stack = Some(ItemStack::new("minecraft:dirt", 64));
                assert!(!g.set_filter(slots, stack.clone()));
                if slots > 0 {
                    assert!(g.set_filter(slots - 1, stack));
                    assert_eq!(g.filter()[slots - 1].as_ref().unwrap().count, limit);
                }
            }
        }
        let mut alembic = golem(Tallow, Core::Basic, "");
        alembic.tallow_job = TallowJob::Alembic;
        assert_eq!(alembic.slot_limit(), 16);
        alembic.core = Core::Strength;
        assert_eq!(alembic.slot_limit(), 32);
    }

    #[test]
    fn any_amount_toggle_is_the_clay_golems() {
        for kind in GolemKind::ALL {
            let mut g = golem(kind, Core::Basic, "");
            g.flip_toggle();
            assert_eq!(g.toggle, matches!(kind, Clay | AdvancedClay));
        }
    }

    #[test]
    fn target_switches_need_the_intelligence_core() {
        let mut g = golem(IronGuardian, Core::Basic, "");
        g.flip_target(TargetSwitch::Players, true);
        assert_eq!(g.targets().bits(), 1);
        g.core = Core::Intelligence;
        assert_eq!(g.targets().bits(), 1);
        for switch in TargetSwitch::ALL {
            g.flip_target(switch, true);
        }
        assert_eq!(g.targets().bits(), 0b1110);
        assert!(!g.targets().has(TargetSwitch::Hostiles));
        assert!(g.targets().has(TargetSwitch::Creepers));
        g.core = Core::Speed;
        assert_eq!(g.targets(), Targets::default());
    }

    #[test]
    fn players_become_targets_only_where_they_may_fight() {
        let mut g = golem(IronGuardian, Core::Intelligence, "");
        g.flip_target(TargetSwitch::Players, false);
        assert!(!g.targets().has(TargetSwitch::Players));
        g.flip_target(TargetSwitch::Players, true);
        assert!(g.targets().has(TargetSwitch::Players));
        // Off again also after the server forbade it.
        g.flip_target(TargetSwitch::Players, false);
        assert!(!g.targets().has(TargetSwitch::Players));
        for switch in [TargetSwitch::Animals, TargetSwitch::Creepers] {
            g.flip_target(switch, false);
            assert!(g.targets().has(switch));
        }
    }

    #[test]
    fn home_container_is_behind_the_clicked_side() {
        let g = GolemState::new(Wood, Core::Basic, BlockPos::new(5, 60, 5), Direction::East);
        assert_eq!(g.home_container(), BlockPos::new(4, 60, 5));
        assert_eq!(
            golem(Wood, Core::Basic, "").home_container(),
            BlockPos::new(1, 63, -3)
        );
    }

    #[test]
    fn drops_come_once() {
        let mut g = golem(Clay, Core::Basic, "H");
        g.set_filter(0, Some(ItemStack::new("minecraft:dirt", 20)));
        g.carried = Some(ItemStack::new("minecraft:stone", 7));
        let counts: Vec<_> = g.take_drops().iter().map(|s| s.count).collect();
        assert_eq!(counts, [20, 7]);
        assert!(g.take_drops().is_empty());
        assert!(g.accessories.has(TopHat));
    }

    #[test]
    fn whole_state_survives_a_save() {
        for kind in GolemKind::ALL {
            let mut g = golem(kind, Core::Intelligence, "HG");
            g.home_facing = Direction::West;
            g.color = 14;
            g.owner = "Azanor".into();
            g.carried = Some(ItemStack::new("minecraft:egg", 9).with_max_stack(16));
            let last = kind.slots().saturating_sub(1);
            g.set_filter(last, Some(ItemStack::new("minecraft:dirt", 12)));
            g.cycle_slot_color(3, false);
            g.flip_toggle();
            g.flip_target(TargetSwitch::Animals, true);
            if kind == Tallow {
                g.tallow_job = TallowJob::Alembic;
            }
            assert_eq!(GolemState::decode(kind, &g.encode()), Ok(g));
        }
    }

    #[test]
    fn saved_keys_are_the_originals() {
        let value: serde_json::Value =
            serde_json::from_str(&golem(Clay, Core::Strength, "BF").encode()).unwrap();
        for key in [
            "HomeX",
            "HomeY",
            "HomeZ",
            "HomeFacing",
            "Color",
            "GolemType",
            "Decoration",
            "ItemCarried",
            "Owner",
            "Watched",
            "toggle",
            "colors",
            "TallowType",
            "Targets",
        ] {
            assert!(value.get(key).is_some(), "{key}");
        }
        assert_eq!(value["Version"], 1);
        assert_eq!(value["GolemType"], 4);
        assert_eq!(value["Decoration"], "BF");
    }

    #[test]
    fn odd_saves_are_read_safely() {
        let g = GolemState::decode(AdvancedClay, "{}").unwrap();
        assert_eq!((g.color, g.slot_color(0), g.targets.bits()), (-1, -1, 1));
        let odd = r#"{"GolemType":9,"Color":99,"HomeFacing":7,"Decoration":"HH?","colors":[4,77],
            "Watched":[{"Slot":8,"item_id":"minecraft:dirt","count":1}]}"#;
        let g = GolemState::decode(AdvancedClay, odd).unwrap();
        assert_eq!((g.core, g.color), (Core::Basic, -1));
        assert_eq!(g.home_facing, Direction::Up);
        assert_eq!(g.accessories.letters(), "H");
        assert_eq!((g.slot_color(0), g.slot_color(1)), (4, -1));
        assert!(g.filter().iter().all(Option::is_none));

        assert_eq!(
            GolemState::decode(Wood, r#"{"Version":2,"HomeX":"moved"}"#),
            Err(DecodeError::Version(2))
        );
        assert!(matches!(
            GolemState::decode(Wood, "not a save"),
            Err(DecodeError::Malformed(_))
        ));
    }
}
