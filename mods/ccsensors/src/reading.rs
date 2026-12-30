//! What a sensor's module sees and says: it finds the targets around the sensor and makes the
//! flat list `name, value, name, value` of them, walking the table of `modules`.
//!
//! What stands in the world comes in through [`World`], which the hooks implement.

use rekkit_core::inventory::ItemStack;

use crate::calls::{parse_target, Member, Modules, Value};
use crate::modules::{module, Look, Module, Needs, Probe, Says, REACTOR_SIZE};
use crate::sensor::{Aim, SENSOR_ID};

/// The furthest any card looks, whatever the setting `max_sensor_range` says.
pub const MAX_RANGE: i32 = 10;

/// No block or entity is further out than this.
const WORLD_EDGE: u32 = 30_000_000;

const NO_TARGETS: &str = "No Available Targets.";
const NO_RESULTS: &str = "no results";
const NO_SUCH_PROBE: &str = "Invalid Reading Id";

/// The rows of a reactor, and its columns without a chamber and in all.
const REACTOR_ROWS: usize = 6;
const REACTOR_LEAST_COLUMNS: usize = 3;
const REACTOR_COLUMNS: usize = 9;

/// A loaded block entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The block's id, `minecraft:chest`.
    pub id: String,
    pub place: [i32; 3],
    /// Whether it holds items in slots.
    pub container: bool,
    /// The other half of a double chest.
    pub partner: Option<[i32; 3]>,
}

/// A loaded entity of any kind, items and arrows too.
#[derive(Clone, Debug, PartialEq)]
pub struct Entity {
    /// The entity's number in the game.
    pub id: i32,
    /// `minecraft:pig`.
    pub kind: String,
    pub place: [f64; 3],
    /// For what lives, players too: health and full health, in half hearts.
    pub health: Option<(f64, f64)>,
    pub player: Option<Player>,
}

/// What only a player has.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    pub level: i32,
    pub armor: i32,
    pub held: Option<ItemStack>,
}

/// The world as the modules see it. No method may load a chunk: what is not loaded is not there.
pub trait World {
    /// Whether the mod with this id is loaded.
    fn has_mod(&self, id: &str) -> bool;

    /// The block entities up to `range` blocks from `center` on each axis, that place included,
    /// in any order. A `range` of 0 asks for the one place.
    fn blocks(&mut self, dimension: &str, center: [i32; 3], range: i32) -> Vec<Block>;

    /// The entities touching the box from `corner - range` to `corner + range`.
    fn entities(&mut self, dimension: &str, corner: [i32; 3], range: i32) -> Vec<Entity>;

    /// The slots of the container at `place`, that half only of a double chest.
    fn slots(&mut self, dimension: &str, place: [i32; 3]) -> Vec<Option<ItemStack>>;

    /// The values of a machine, one for each of `keys` in their order, `Nil` for a key it does not
    /// know. The keys are those of `modules`, or any text a program asked for.
    /// RedPower's `Charge` is ten times the voltage.
    fn values(&mut self, dimension: &str, block: &Block, keys: &[&str]) -> Vec<Value>;

    /// The same for the World card's keys, of the surroundings of the sensor at `place`.
    fn surroundings(&mut self, dimension: &str, place: [i32; 3], keys: &[&str]) -> Vec<Value>;
}

/// The modules at work in `world`: what `calls::call` takes.
#[derive(Debug)]
pub struct Reader<'a, W> {
    pub world: &'a mut W,
    /// The setting `max_sensor_range`.
    pub max_range: i32,
}

enum Thing {
    Here,
    Block(Block),
    Entity(Entity),
}

struct Target {
    name: String,
    /// The full id.
    kind: String,
    place: [i32; 3],
    thing: Thing,
}

impl Target {
    fn here(name: &str, place: [i32; 3]) -> Self {
        Self {
            name: name.to_owned(),
            kind: SENSOR_ID.to_owned(),
            place,
            thing: Thing::Here,
        }
    }

    fn block(block: Block) -> Self {
        let name = if block.partner.is_some() {
            "LargeChest"
        } else {
            path(&block.id)
        };
        Self {
            name: name.to_owned(),
            kind: block.id.clone(),
            place: block.place,
            thing: Thing::Block(block),
        }
    }

    fn entity(entity: Entity) -> Self {
        Self {
            name: entity.name().to_owned(),
            kind: entity.kind.clone(),
            // Cut towards zero.
            place: entity.place.map(|at| at as i32),
            thing: Thing::Entity(entity),
        }
    }

    /// As `getAvailableTargets` gives it and `setTarget` takes it.
    fn text(&self) -> String {
        let [x, y, z] = self.place;
        format!("{},{x},{y},{z}", self.name)
    }

    fn info(&self) -> Vec<Value> {
        let [x, y, z] = self.place;
        let mut out = Vec::new();
        pair(&mut out, "name", self.name.as_str());
        pair(&mut out, "type", self.kind.as_str());
        pair(&mut out, "xCoord", x);
        pair(&mut out, "yCoord", y);
        pair(&mut out, "zCoord", z);
        out
    }
}

impl Entity {
    /// A player's own name, else the id's path.
    fn name(&self) -> &str {
        self.player
            .as_ref()
            .map_or_else(|| path(&self.kind), |player| &player.name)
    }

    /// Empty for what does not live. `kind` is what it calls its type.
    fn living(&self, kind: &str, corner: [i32; 3]) -> Vec<Value> {
        let mut out = Vec::new();
        let Some((health, full)) = self.health else {
            return out;
        };
        pair(&mut out, "name", self.name());
        if let Some(player) = &self.player {
            pair(&mut out, "level", player.level);
        }
        pair(&mut out, "type", kind);
        pair(&mut out, "health", health);
        pair(&mut out, "maxhealth", full);
        pair(&mut out, "distance", distance(self.place, corner));
        pair(&mut out, "id", self.id);
        out
    }
}

impl<W: World> Reader<'_, W> {
    /// The targets of a probe around the sensor, in the order they are listed and read.
    fn look(&mut self, member: &Member, module: &Module, probe: &Probe, range: i32) -> Vec<Target> {
        let place = member.place;
        // The Inventory card has its own range, which `setSensorRange` never reaches.
        let range = match probe.look {
            Look::Containers => module.range,
            _ => range,
        };
        // Entities too, which the original does not clamp: a huge range would scan the world.
        let range = range.min(self.max_range).clamp(1, MAX_RANGE);
        match probe.look {
            Look::Here(name) => vec![Target::here(name, place)],
            Look::Entities => self
                .world
                .entities(&member.dimension, place, range)
                .into_iter()
                .map(Target::entity)
                .collect(),
            Look::AnyBlock | Look::Containers | Look::Blocks(_) => {
                let mut blocks = self.world.blocks(&member.dimension, place, range);
                blocks.retain(|block| block.place != place && fits(probe.look, block));
                blocks.sort_by_key(|block| (block.place[1], block.place[0], block.place[2]));

                let mut halves = Vec::new();
                blocks
                    .into_iter()
                    .filter_map(|block| {
                        // A double chest counts once, at the half found first.
                        if halves.contains(&block.place) {
                            return None;
                        }
                        let block = seen(probe.look, block);
                        halves.extend(block.partner);
                        Some(Target::block(block))
                    })
                    .collect()
            }
        }
    }

    /// What stands at the chosen place now, whatever its kind or distance.
    fn chosen(&mut self, dimension: &str, look: Look, text: &str) -> Option<Target> {
        let (name, place) = parse_target(text)?;
        // A program can name any place; past the world's edge the box around it could overflow.
        if place.iter().any(|at| at.unsigned_abs() > WORLD_EDGE) {
            return None;
        }
        if look == Look::Entities {
            return self
                .world
                .entities(dimension, place, 1)
                .into_iter()
                .map(Target::entity)
                .find(|target| target.place == place && target.name == name);
        }
        self.world
            .blocks(dimension, place, 0)
            .into_iter()
            .find(|block| block.place == place)
            .map(|block| Target::block(seen(look, block)))
    }

    /// What one target adds to the answer. Nothing when it is not of the probe's kind.
    fn say(
        &mut self,
        member: &Member,
        probe: &Probe,
        target: &Target,
        fields: &[String],
    ) -> Vec<Value> {
        let dimension = &member.dimension;
        let mut out = Vec::new();
        match (probe.says, &target.thing) {
            (Says::Info, _) => return target.info(),
            (Says::AllValues, Thing::Here) => {
                let values = self.world.surroundings(dimension, target.place, probe.keys);
                add_known(&mut out, probe.keys, values);
            }
            (says, Thing::Block(block)) if fits(probe.look, block) => match says {
                Says::Values => {
                    let asked: Vec<&str> = fields.iter().map(String::as_str).collect();
                    let keys = if asked.is_empty() { probe.keys } else { &asked };
                    let values = self.world.values(dimension, block, keys);
                    add_known(&mut out, keys, values);
                }
                Says::SlotCounts => {
                    let slots = self.slots(dimension, block);
                    let used = slots.iter().flatten().count();
                    let items: f64 = slots
                        .iter()
                        .flatten()
                        .map(|stack| f64::from(stack.count))
                        .sum();
                    let counts = [
                        (slots.len() - used) as f64,
                        used as f64,
                        slots.len() as f64,
                        items,
                    ];
                    for (&key, count) in probe.keys.iter().zip(counts) {
                        pair(&mut out, key, count);
                    }
                }
                Says::Slots => {
                    for (slot, stack) in self.slots(dimension, block).iter().enumerate() {
                        if let Some(stack) = stack {
                            if fields.is_empty() || fields.contains(&stack.item_id) {
                                out.extend([Value::Num(slot as f64), item_text(stack).into()]);
                            }
                        }
                    }
                }
                Says::ReactorSlots => {
                    let columns = match self.world.values(dimension, block, &[REACTOR_SIZE]).first()
                    {
                        Some(Value::Num(chambers)) => {
                            (REACTOR_LEAST_COLUMNS + *chambers as usize).min(REACTOR_COLUMNS)
                        }
                        _ => REACTOR_COLUMNS,
                    };
                    let slots = self.slots(dimension, block);
                    for x in 0..columns {
                        for y in 0..REACTOR_ROWS {
                            if let Some(Some(stack)) = slots.get(y * REACTOR_COLUMNS + x) {
                                out.extend([format!("{x},{y}").into(), item_text(stack).into()]);
                            }
                        }
                    }
                }
                _ => {}
            },
            (Says::Living, Thing::Entity(entity)) => {
                return entity.living(&entity.kind, member.place)
            }
            (Says::Players, Thing::Entity(entity)) => {
                if let Some(player) = &entity.player {
                    out = entity.living("Player", member.place);
                    pair(&mut out, "ArmorValue", player.armor);
                    let held = player.held.as_ref().map(|stack| stack.item_id.as_str());
                    pair(&mut out, "heldItem", held.unwrap_or_default());
                }
            }
            (Says::Animals, Thing::Entity(_)) => {
                pair(&mut out, "type", target.kind.as_str());
                pair(&mut out, "name", target.name.as_str());
            }
            _ => {}
        }
        out
    }

    /// The slots of a container, of a double chest those of the half found first before the other's.
    fn slots(&mut self, dimension: &str, block: &Block) -> Vec<Option<ItemStack>> {
        let mut slots = self.world.slots(dimension, block.place);
        if let Some(partner) = block.partner {
            slots.extend(self.world.slots(dimension, partner));
        }
        slots
    }
}

impl<W: World> Modules for Reader<'_, W> {
    fn enabled(&self, number: u8) -> bool {
        module(number).is_some_and(|module| match module.needs {
            Needs::Nothing => true,
            Needs::Mod(id) => self.world.has_mod(id),
            Needs::Never => false,
        })
    }

    fn full_name(&self, number: u8) -> &'static str {
        module(number).map_or("Unknown", |module| module.full_name)
    }

    fn short_name(&self, number: u8) -> &'static str {
        module(number).map_or("Unknown", |module| module.short_name)
    }

    fn probes(&self, number: u8) -> &'static [&'static str] {
        module(number).map_or(&[], |module| module.names)
    }

    fn target_ids(&self, number: u8, probe: usize) -> String {
        find(i32::from(number), probe).map_or_else(String::new, |(_, probe)| probe.target_ids())
    }

    fn fields(&self, number: u8, probe: usize) -> String {
        find(i32::from(number), probe).map_or_else(String::new, |(_, probe)| probe.keys.join(","))
    }

    fn targets(&mut self, member: &Member, probe: usize, range: i32) -> Vec<String> {
        find(member.sensor.module(), probe).map_or_else(Vec::new, |(module, probe)| {
            self.look(member, module, probe, range)
                .iter()
                .map(Target::text)
                .collect()
        })
    }

    fn read(&mut self, member: &Member, aim: &Aim, fields: &[String]) -> Vec<Value> {
        let probe = usize::try_from(member.sensor.probe()).ok();
        let Some((module, probe)) = probe.and_then(|probe| find(member.sensor.module(), probe))
        else {
            return vec![NO_SUCH_PROBE.into()];
        };

        let mut targets = match &aim.target {
            // The World card has nothing to choose.
            Some(text) if !matches!(probe.look, Look::Here(_)) => {
                match self.chosen(&member.dimension, probe.look, text) {
                    Some(target) => vec![target],
                    None => return vec![NO_TARGETS.into()],
                }
            }
            _ => self.look(member, module, probe, aim.range),
        };
        if probe.says == Says::Info {
            targets.truncate(1);
        }

        let mut out = Vec::new();
        for target in &targets {
            out.extend(self.say(member, probe, target, fields));
        }
        // The Inventory card alone answers nothing at all.
        if out.is_empty() && probe.look != Look::Containers {
            out.push(NO_RESULTS.into());
        }
        out
    }
}

fn find(number: i32, probe: usize) -> Option<(&'static Module, &'static Probe)> {
    let module = module(u8::try_from(number).ok()?)?;
    Some((module, module.probes.get(probe)?))
}

fn fits(look: Look, block: &Block) -> bool {
    match look {
        Look::AnyBlock => true,
        Look::Containers => block.container && block.id != SENSOR_ID,
        Look::Blocks(ids) => ids.contains(&block.id.as_str()),
        Look::Here(_) | Look::Entities => false,
    }
}

/// Only the Inventory card takes the halves of a double chest together.
fn seen(look: Look, mut block: Block) -> Block {
    if look != Look::Containers {
        block.partner = None;
    }
    block
}

fn pair(out: &mut Vec<Value>, key: &str, value: impl Into<Value>) {
    out.extend([key.into(), value.into()]);
}

/// Adds the keys that have a value; one without is left out, key and all.
fn add_known(out: &mut Vec<Value>, keys: &[&str], values: Vec<Value>) {
    for (key, value) in keys.iter().zip(values) {
        if value != Value::Nil {
            pair(out, key, value);
        }
    }
}

fn path(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, path)| path)
}

/// `5*minecraft:stone@0`.
fn item_text(stack: &ItemStack) -> String {
    format!("{}*{}@{}", stack.count, stack.item_id, stack.damage)
}

/// To the sensor's corner, rounded to a whole number.
fn distance(from: [f64; 3], corner: [i32; 3]) -> f64 {
    from.iter()
        .zip(corner)
        .map(|(from, to)| (from - f64::from(to)).powi(2))
        .sum::<f64>()
        .sqrt()
        .round()
}
