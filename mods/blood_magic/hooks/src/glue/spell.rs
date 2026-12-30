use std::cell::RefCell;

use blood_magic::spell::chain::{Block, Chain, Paradigm, Spells, run};
use blood_magic::spell::effect::{Element, Enhancement, Modifier};
use blood_magic::world::Pos;
use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::Game;

use super::spell_items;

const NAMESPACE: &str = "blood_magic:";

#[derive(Clone, Copy)]
enum Family {

    Paradigm(Paradigm),

    Spell(Block),
}

const fn enhancer(kind: Enhancement, limit: u8) -> Family {
    Family::Spell(Block::Enhancement { kind, limit })
}

const FAMILIES: [(&str, Family); 28] = [
    ("particle_generator", Family::Paradigm(Paradigm::Projectile)),
    ("self_augmentator", Family::Paradigm(Paradigm::SelfCast)),
    ("melee_aggregator", Family::Paradigm(Paradigm::Melee)),
    ("tool_forger", Family::Paradigm(Paradigm::Tool)),
    ("spell_conduit", Family::Spell(Block::Pass)),
    (
        "crucible_of_fire",
        Family::Spell(Block::Effect(Element::Fire)),
    ),
    ("ice_maker", Family::Spell(Block::Effect(Element::Ice))),
    (
        "wind_generator",
        Family::Spell(Block::Effect(Element::Wind)),
    ),
    ("earth_former", Family::Spell(Block::Effect(Element::Earth))),
    (
        "default_spell_modifier",
        Family::Spell(Block::Modifier(Modifier::Default)),
    ),
    (
        "offensive_spell_modifier",
        Family::Spell(Block::Modifier(Modifier::Offensive)),
    ),
    (
        "defensive_spell_modifier",
        Family::Spell(Block::Modifier(Modifier::Defensive)),
    ),
    (
        "environmental_spell_modifier",
        Family::Spell(Block::Modifier(Modifier::Environmental)),
    ),
    ("unstable_spell_empowerer", enhancer(Enhancement::Power, 1)),
    ("standard_spell_empowerer", enhancer(Enhancement::Power, 2)),
    (
        "reinforced_spell_empowerer",
        enhancer(Enhancement::Power, 3),
    ),
    ("imbued_spell_empowerer", enhancer(Enhancement::Power, 4)),
    ("demonic_spell_empowerer", enhancer(Enhancement::Power, 5)),
    ("unstable_spell_dampener", enhancer(Enhancement::Cost, 1)),
    ("standard_spell_dampener", enhancer(Enhancement::Cost, 2)),
    ("reinforced_spell_dampener", enhancer(Enhancement::Cost, 3)),
    ("imbued_spell_dampener", enhancer(Enhancement::Cost, 4)),
    ("demonic_spell_dampener", enhancer(Enhancement::Cost, 5)),
    (
        "unstable_spell_augmentor",
        enhancer(Enhancement::Potency, 1),
    ),
    (
        "standard_spell_augmentor",
        enhancer(Enhancement::Potency, 2),
    ),
    (
        "reinforced_spell_augmentor",
        enhancer(Enhancement::Potency, 3),
    ),
    ("imbued_spell_augmentor", enhancer(Enhancement::Potency, 4)),
    ("demonic_spell_augmentor", enhancer(Enhancement::Potency, 5)),
];

fn family(id: &str) -> Option<Family> {
    let name = id.strip_prefix(NAMESPACE)?;
    FAMILIES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, family)| *family)
}

#[derive(Clone, Copy)]
struct Faces {
    input: Direction,
    output: Direction,
}

impl Faces {

    fn fresh() -> Self {
        Self {
            input: Direction::Down,
            output: Direction::Up,
        }
    }

    fn load(nbt: &Compound) -> Self {
        Self {
            input: face_key(nbt, "inputFace"),
            output: face_key(nbt, "outputFace"),
        }
    }

    fn store(&self, nbt: &mut Compound) {
        nbt.insert("inputFace".into(), Tag::Int(self.input as i32));
        nbt.insert("outputFace".into(), Tag::Int(self.output as i32));
    }
}

fn face_key(nbt: &Compound, key: &str) -> Direction {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Direction::ALL
            .get(*v as usize)
            .copied()
            .unwrap_or(Direction::Down),
        _ => Direction::Down,
    }
}

fn next_face(current: Direction, other: Direction) -> Direction {
    let mut index = (current as usize + 1) % 6;
    if Direction::ALL[index] == other {
        index = (index + 1) % 6;
    }
    Direction::ALL[index]
}

fn step(at: Pos, d: Direction) -> Pos {
    let [dx, dy, dz] = d.offset();
    [at[0] + dx, at[1] + dy, at[2] + dz]
}

fn turn(game: &mut Game<'_>, pos: Pos, input: bool) -> bool {
    let turned = game.native_with_mod_block_entity(pos, |other| {
        let mut faces = Faces::load(&other.nbt);
        if input {
            faces.input = next_face(faces.input, faces.output);
        } else {
            faces.output = next_face(faces.output, faces.input);
        }
        faces.store(&mut other.nbt);
        faces
    });
    let Some(faces) = turned else {
        return false;
    };

    game.native_set_block_property(pos, "input", side_name(faces.input));
    game.native_set_block_property(pos, "output", side_name(faces.output));
    game.sync(pos);
    true
}

const fn side_name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

fn click(game: &mut Game<'_>, pos: Pos) -> bool {
    let Some(family) = family(&game.native_block(pos)) else {
        return false;
    };
    let sneaking = game.is_sneaking();
    match family {
        Family::Paradigm(_) => !sneaking && turn(game, pos, false),
        Family::Spell(_) => turn(game, pos, sneaking),
    }
}

pub(super) fn load(game: &mut Game<'_>, pos: Pos) {
    game.level.load_chunk(game.host, [pos[0] >> 4, pos[2] >> 4]);
}

struct World<'g, 'h>(RefCell<&'g mut Game<'h>>);

impl World<'_, '_> {
    fn family(&self, at: Pos) -> Option<Family> {
        let mut game = self.0.borrow_mut();
        load(&mut game, at);
        family(&game.native_block(at))
    }

    fn faces(&self, at: Pos) -> Option<Faces> {
        self.0
            .borrow_mut()
            .native_with_mod_block_entity(at, |other| Faces::load(&other.nbt))
    }

    fn accepting(&self, from: Pos, out: Direction) -> Option<Pos> {
        let to = step(from, out);
        let Family::Spell(_) = self.family(to)? else {
            return None;
        };
        (self.faces(to)?.input == out.opposite()).then_some(to)
    }
}

impl Spells for World<'_, '_> {
    fn block_at(&self, at: Pos) -> Option<(Block, Option<Pos>)> {
        let Family::Spell(block) = self.family(at)? else {
            return None;
        };
        let faces = self.faces(at)?;
        Some((block, self.accepting(at, faces.output)))
    }
}

pub(super) fn paradigm_at(game: &Game<'_>, pos: Pos) -> Option<Paradigm> {
    match family(&game.native_block(pos))? {
        Family::Paradigm(paradigm) => Some(paradigm),
        Family::Spell(_) => None,
    }
}

pub(super) fn walk(game: &mut Game<'_>, pos: Pos) -> Option<(Paradigm, Chain)> {
    let paradigm = paradigm_at(game, pos)?;
    let world = World(RefCell::new(game));
    let output = world.faces(pos)?.output;
    let start = world.accepting(pos, output);
    Some((paradigm, run(&world, paradigm, start)))
}

pub fn register(r: &mut dyn Registrar) {
    let names = FAMILIES.map(|(name, _)| name);
    let entity = r.block_entity_type("spell_block").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&entity, SpellBlock) {
        log::error!("{NAMESPACE}spell_block: {error:?}");
    }
}

struct SpellBlock;

#[mod_api::horizon_part]
impl BlockPart for SpellBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {

        event.click.stack.as_ref()?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);

        if spell_items::link_paradigm(&mut game, pos, event.click.stack) {
            return game.answer();
        }
        click(&mut game, pos).then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        click(&mut game, pos).then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SpellBlock {

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        Faces::fresh().store(&mut nbt);
        Some(nbt)
    }
}
