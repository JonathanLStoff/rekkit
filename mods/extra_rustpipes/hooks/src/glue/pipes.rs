use super::teleport::{self, OWNER};
use super::{items, liquids, screens};
use ap::filter::POWER;
use ap::{Direction, Family, Kind, Material, Neighbour, PIPES, Pipe};
use mod_api::*;
use rekkit_core::materials::is_wrench;
use rekkit_core::pipe::item_kinds;
use rekkit_core::pipe::liquid::CAPACITY_MB;
use rekkit_hooks::power::{MJ, MJ_CONDUIT, MjConduit, MjReceiver, MjStore};
use rekkit_hooks::{Entity, Game, bridge, conduit, game, power};
use std::collections::BTreeMap;
use std::sync::Mutex;

const SEEN: &str = "seen";
const POWERED: &str = "powered";

pub const LINKED: &str = "linked";
const COUNT_EVERY: i64 = 20;

static CHANGES: Mutex<BTreeMap<[i32; 3], i32>> = Mutex::new(BTreeMap::new());

static GONE_DARK: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let names = PIPES.map(|(name, _)| name);
    let entity = r.block_entity_type("pipe").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&entity, PipeBlock) {
        log::error!("extra_rustpipes:pipe: {error:?}");
    }
    r.block_entity_capability(&conduit::ITEM_CONDUIT, &entity, |host, at| {
        let kind = kind_at(&Game::at(host, at.level), at.pos)?;
        (kind.acts_as().family == Family::Items).then(|| Box::new(Entrance(at, kind)) as Box<_>)
    });
    r.block_entity_capability(&FLUIDS, &entity, |host, at| {
        let kind = kind_at(&Game::at(host, at.level), at.pos)?;
        (kind.acts_as().family == Family::Liquids).then(|| Box::new(Entrance(at, kind)) as Box<_>)
    });
    r.block_entity_capability(&MJ, &entity, |host, at| {
        let kind = kind_at(&Game::at(host, at.level), at.pos)?;
        (kind == Kind::AdvancedWood).then(|| Box::new(Entrance(at, kind)) as Box<_>)
    });
    r.block_entity_capability(&MJ_CONDUIT, &entity, |host, at| {
        let kind = kind_at(&Game::at(host, at.level), at.pos)?;
        (kind == Kind::PowerTeleport).then(|| Box::new(Entrance(at, kind)) as Box<_>)
    });
}

fn kind_at(game: &Game, pos: [i32; 3]) -> Option<Kind> {
    Kind::from_id(&game.native_block(pos))
}

fn pipe(block: &str) -> Option<Pipe> {
    let ours = Kind::from_id(block).map(Kind::acts_as);
    ours.or_else(|| Pipe::from_id(block))
}

pub fn is_pipe(game: &Game, pos: [i32; 3]) -> bool {
    pipe(&game.native_block(pos)).is_some()
}

pub fn is_pipe_of(game: &Game, pos: [i32; 3], family: Family) -> bool {
    pipe(&game.native_block(pos)).is_some_and(|pipe| pipe.family == family)
}

pub fn next(pos: [i32; 3], side: Direction) -> [i32; 3] {
    let [x, y, z] = side.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn notify_around(game: &mut Game, pos: [i32; 3]) {
    for side in Direction::ALL {
        game.native_update_signal_neighbors(next(pos, side));
    }
}

pub fn settle_signals(host: &mut dyn ServerHost) {
    let gone = GONE_DARK
        .lock()
        .map(|mut gone| std::mem::take(&mut *gone))
        .unwrap_or_default();
    for (dimension, pos) in gone {
        if let Some(level) = host.level(&dimension) {
            notify_around(&mut Game::at(host, level), pos);
        }
    }
}

struct Entrance(BlockSide, Kind);

impl Entrance {
    fn from(&self) -> Option<Direction> {
        let to = self.0.side?;
        Direction::ALL
            .into_iter()
            .find(|&side| game::face(side) == to)
    }
}

impl conduit::ItemConduit for Entrance {
    fn connects_items(&self, host: &mut dyn ServerHost) -> bool {
        let Some(from) = self.from() else {
            return false;
        };
        let game = Game::at(host, self.0.level);
        let beside = pipe(&game.native_block(next(self.0.pos, from)));
        beside.is_none_or(|beside| self.1.acts_as().joins(Neighbour::Pipe(beside), false))
    }

    fn insert_item(&self, host: &mut dyn ServerHost, stack: ItemStack) -> bool {
        let Some(from) = self.from() else {
            return false;
        };
        let mut game = Game::at(host, self.0.level);
        let stack = bridge::stack(&game.stack(&stack));
        items::enter(&mut game, self.0.pos, from, stack)
    }
}

impl ResourceHandler<FluidResource> for Entrance {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        None
    }

    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        0
    }

    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        CAPACITY_MB
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let (Some(from), Some(key)) = (self.from(), fluid.fluid().key()) else {
            return 0;
        };
        let name = key.id(host);
        let mut game = Game::at(host, self.0.level);
        if self.1.teleports() {
            return teleport::pour(&mut game, self.0.pos, &name, amount);
        }
        match At::read(&game, self.0.pos) {
            Some(at) => liquids::pour(&mut game, &at, from, &name, amount),
            None => 0,
        }
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
}

impl MjReceiver for Entrance {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let mut game = Game::at(host, self.0.level);
        let held =
            game.native_with_mod_block_entity(self.0.pos, |entity| items::power(&entity.nbt));
        MjStore {
            stored: held.unwrap_or_default().stored.into(),
            capacity: POWER.capacity.into(),
            min_in: POWER.min_in.into(),
            max_in: POWER.max_in.into(),
        }
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        let mut game = Game::at(host, self.0.level);
        game.native_with_mod_block_entity(self.0.pos, |entity| {
            let mut power = items::power(&entity.nbt);
            power.receive(&POWER, mj as f32);
            items::set_power(&mut entity.nbt, &power);
        });
    }
}

impl MjConduit for Entrance {
    fn asked(&self, _: &mut dyn ServerHost) -> f64 {
        0.0
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        teleport::feed(&mut Game::at(host, self.0.level), self.0.pos, mj);
    }

    fn request(&self, host: &mut dyn ServerHost, mj: i32) {
        teleport::ask(&mut Game::at(host, self.0.level), self.0.pos, mj);
    }
}

pub struct At {
    pub pos: [i32; 3],
    pub kind: Kind,

    pub joined: u8,

    wooden: u8,

    pub facing: Option<Direction>,
}

fn label(side: Direction) -> &'static str {
    ["down", "up", "north", "south", "west", "east"][side as usize]
}

impl At {
    pub fn read(game: &Game, pos: [i32; 3]) -> Option<Self> {
        let kind = kind_at(game, pos)?;
        let named = |side: &Direction, value: &str| value == label(*side);
        let facing = game.native_block_property(pos, "facing");
        let sides = |test: &dyn Fn(Direction) -> bool| {
            let on = Direction::ALL.into_iter().filter(|&side| test(side));
            on.fold(0, |all, side| all | side.bit())
        };
        Some(Self {
            pos,
            kind,
            joined: sides(&|side| {
                game.native_block_property(pos, label(side)).as_deref() == Some("true")
            }),
            wooden: sides(&|side| {
                kind == Kind::Distributor
                    && pipe(&game.native_block(next(pos, side)))
                        .is_some_and(|pipe| pipe.material == Material::Wood)
            }),
            facing: facing.and_then(|to| Direction::ALL.into_iter().find(|side| named(side, &to))),
        })
    }

    pub fn joins(&self, side: Direction) -> bool {
        self.joined & side.bit() != 0
    }

    pub fn feeds(&self, side: Direction) -> bool {
        self.joins(side) && self.wooden & side.bit() == 0
    }

    pub fn point(&mut self, game: &mut Game, to: Option<Direction>) {
        if self.facing != to {
            self.facing = to;
            game.native_set_block_property(self.pos, "facing", to.map_or("none", label));
        }
    }
}

fn joins(game: &mut Game, pos: [i32; 3], kind: Kind, side: Direction) -> bool {
    let (to, face) = (next(pos, side), game::face(side.opposite()));
    let block = game.native_block(to);
    let me = kind.acts_as();
    if let Some(pipe) = pipe(&block) {
        return me.joins(Neighbour::Pipe(pipe), false);
    }
    match me.family {
        Family::Items if kind == Kind::Distributor && block.starts_with("buildrust:engine_") => {
            false
        }

        Family::Items if conduit::item_joins(game, pos, side) => true,
        Family::Power => power::conduit(game, pos, side).is_some(),
        _ if kind.teleports() => false,
        Family::Items => {
            let slots = game.native_container_slots(to, face);
            slots.is_some_and(|slots| !slots.is_empty())
        }
        Family::Liquids => {
            let tanks = game.level.capability(game.host, &FLUIDS, to, Some(face));
            tanks.is_some_and(|tanks| tanks.size(game.host) > 0)
        }

        Family::Structure => false,
    }
}

pub fn gives(game: &mut Game, at: &At, side: Direction) -> bool {
    at.joins(side) && !is_pipe(game, next(at.pos, side)) && !conduit::item_joins(game, at.pos, side)
}

fn join(game: &mut Game, at: &mut At, nbt: &Compound, fresh: bool) {
    for side in Direction::ALL {
        let joined = joins(game, at.pos, at.kind, side);
        if joined != at.joins(side) {
            at.joined ^= side.bit();
            let joined = if joined { "true" } else { "false" };
            game.native_set_block_property(at.pos, label(side), joined);
        }
    }
    let to = match at.kind {
        Kind::AdvancedWood => {
            let sources = Direction::ALL.map(|side| gives(game, at, side));
            let current = at.facing.or(fresh.then_some(Direction::Down));
            item_kinds::keep_source(current, |side| sources[side as usize])
        }

        Kind::Distributor if fresh => {
            Some(items::turns(nbt).next(Direction::Up, |side| at.feeds(side)))
        }
        _ => return,
    };
    at.point(game, to);
}

fn turn(game: &mut Game, at: &mut At) {
    let to = match at.kind {
        Kind::AdvancedWood => {
            let sources = Direction::ALL.map(|side| gives(game, at, side));
            item_kinds::next_source(at.facing, |side| sources[side as usize])
        }
        Kind::Distributor => {
            let nbt = game.native_with_mod_block_entity(at.pos, |entity| items::turns(&entity.nbt));
            let from = at.facing.unwrap_or(Direction::Down);
            Some(nbt.unwrap_or_default().next(from, |side| at.feeds(side)))
        }
        _ => return,
    };
    at.point(game, to);
}

fn click(
    host: &mut dyn ServerHost,
    player: u128,
    pos: [i32; 3],
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let name = host.player(player).and_then(|player| player.name(&*host));
    let mut game = Game::new(host)?.with_player(player, held);
    let mut at = At::read(&game, pos)?;
    if at.kind.teleports() {
        let named = game.native_with_mod_block_entity(pos, |entity| {
            if let (true, Some(name)) = (teleport::owner(&entity.nbt).is_empty(), &name) {
                entity
                    .nbt
                    .insert(OWNER.into(), Tag::String(name.as_str().into()));
                return true;
            }
            false
        });
        if named == Some(true) {
            game.sync(pos);
        }
    }
    let held = held.map(|held| game.item_id(held.item()));
    if held.as_deref().and_then(pipe).is_some() {
        return Some(InteractionResult::Pass);
    }
    let face = ap::screens::Face::of(at.kind)?;
    if held.as_deref().is_some_and(is_wrench) {
        if at.kind.teleports() {
            return None;
        }
        turn(&mut game, &mut at);
        return Some(InteractionResult::Success);
    }
    screens::open(&mut game, player, pos, face).then_some(InteractionResult::Success)
}

pub struct PipeBlock;

#[mod_api::horizon_part]
impl BlockPart for PipeBlock {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        if let Ok(mut counts) = CHANGES.lock() {
            let BlockPos { x, y, z } = event.pos;
            *counts.entry([x, y, z]).or_default() += 1;
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        click(host, event.click.player, event.click.pos, Some(held))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        click(host, event.click.player, event.click.pos, None)
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, POWERED) == Some("true") {
            event.signal = 15;
        }
    }

    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        if level.state_property(event.state, POWERED) == Some("true")
            && let Ok(mut gone) = GONE_DARK.lock()
        {
            let BlockPos { x, y, z } = event.pos;
            gone.push((event.dimension.key().id().to_string(), [x, y, z]));
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PipeBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let seen = match event.entity.nbt.get(&SEEN.into()) {
            Some(Tag::Int(seen)) => Some(*seen),
            _ => None,
        };
        let count = CHANGES
            .lock()
            .map_or(0, |counts| counts.get(&event.pos).copied().unwrap_or(0));
        let (fresh, stale) = (seen.is_none(), seen != Some(count));
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let Some(kind) = kind_at(&game, event.pos) else {
            return;
        };
        let nbt = &event.entity.nbt;
        let busy = items::busy(nbt) || nbt.contains_key(&liquids::LIQUID.into());
        if !stale && !kind.teleports() && !busy {
            return;
        }
        let Some(mut at) = At::read(&game, event.pos) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        if stale {
            join(&mut game, &mut at, &entity.nbt, fresh);
            entity.nbt.insert(SEEN.into(), Tag::Int(count));
        }
        if kind.teleports() {
            teleport::here(game.level, at.pos, teleport::read(kind, &entity.nbt));
            if fresh || game.game_time() % COUNT_EVERY == 0 {
                let linked = teleport::connected(&mut game, at.pos, true).len() as i32;
                let before = entity.nbt.insert(LINKED.into(), Tag::Int(linked));
                if before != Some(Tag::Int(linked)) {
                    game.sync(at.pos);
                }
            }
        }
        match kind.acts_as().family {
            Family::Items => items::tick(&mut game, &mut at, &mut entity),
            Family::Liquids if !kind.teleports() => liquids::tick(&mut game, &at, &mut entity),
            _ => {}
        }
        let lit = match kind {
            Kind::ItemsRedstone => Some(entity.nbt.contains_key(&"state".into())),
            Kind::LiquidsRedstone => Some(liquids::full(&entity.nbt)),
            _ => None,
        };
        if let Some(lit) = lit {
            let lit = if lit { "true" } else { "false" };
            if game.native_block_property(at.pos, POWERED).as_deref() != Some(lit) {
                game.native_set_block_property(at.pos, POWERED, lit);
                game.native_update_signal_neighbors(at.pos);
                notify_around(&mut game, at.pos);
            }
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(items::drops(&event.entity.nbt));
    }
}
