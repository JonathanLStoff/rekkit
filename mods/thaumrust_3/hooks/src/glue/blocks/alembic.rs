//! The arcane alembic (`TileAlembic`): placing it, what others put in and take out, and the flux it leaves.

use super::removed::{self, Removed, Saved};
use crate::glue::aura;
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, machine};
use tc::alembic::{Alembic, BLOCK, CRUCIBLE, Clicked, placement};
use tc::aspects::aspect::Aspect;

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, AlembicBlock);
    let entity = r.block_entity_type("arcane_alembic");
    let entity = entity.blocks(&["arcane_alembic"]).build();
    if let Err(error) = r.block_entity_part(&entity, AlembicEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// What the alembic at `pos` holds; none if no alembic stands there.
pub fn get(game: &mut Game, pos: [i32; 3]) -> Option<Alembic> {
    edit(game, pos, |alembic| *alembic)
}

/// Takes the whole amount, or nothing and answers false.
#[must_use = "nothing was taken if this is false"]
pub fn take(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |alembic| alembic.take(aspect, amount)).unwrap_or(false)
}

/// Replaces what is inside, for a command; false if no alembic stands there.
pub fn set(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |alembic| {
        *alembic = Alembic::holding(aspect, amount);
    })
    .is_some()
}

/// Runs `f` on the alembic at `pos`. A change is saved and sent to the clients.
fn edit<R>(game: &mut Game, pos: [i32; 3], f: impl FnOnce(&mut Alembic) -> R) -> Option<R> {
    if game.native_block(pos) != BLOCK {
        return None;
    }
    let (out, changed) = game.native_with_mod_block_entity(pos, |entity| {
        let before: Alembic = machine::load(&entity.nbt).unwrap_or_default();
        let mut alembic = before;
        let out = f(&mut alembic);
        if alembic != before {
            machine::store(&mut entity.nbt, &alembic);
        }
        (out, alembic != before)
    })?;
    if changed {
        game.sync(pos);
    }
    Some(out)
}

/// Where a broken alembic stood, and what it held, as it is saved.
type Spill = ([i32; 3], Aspect, i32);

/// The saved copy of [`GONE`], so that a stop before the next tick loses nothing.
static SPILLS: Saved<(Aspect, i32)> = AttachmentType {
    namespace: "thaumrust_3",
    name: "alembic_spills",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |spills| {
            let flat = spills.iter().map(|&(pos, (of, much))| (pos, of, much));
            let bytes = serde_json::to_vec(&flat.collect::<Vec<Spill>>())
                .map_err(|_| AttachmentError::Decode)?;
            Ok([("spills".into(), Tag::ByteArray(bytes))].into())
        },
        decode: |saved| match saved.get(&"spills".into()) {
            Some(Tag::ByteArray(bytes)) => {
                let flat: Vec<Spill> =
                    serde_json::from_slice(bytes).map_err(|_| AttachmentError::Decode)?;
                let spills = flat.into_iter().map(|(pos, of, much)| (pos, (of, much)));
                Ok(spills.collect())
            }
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Every alembic with contents that went. The hook that hears of it may not change the world, so `tick` spills them.
static GONE: Removed<(Aspect, i32)> = Removed::new();

/// `block_changed_by`.
pub fn changed(level: &dyn LevelHost, event: &BlockChangedByEvent<'_>) {
    GONE.changed(level, event, BLOCK, contents);
}

/// `level_load`.
pub fn level_opened(dimension: &str) {
    GONE.level_opened(dimension);
}

/// `server_stopped`.
pub fn stopped() {
    GONE.clear();
}

fn contents(nbt: &Compound) -> Option<(Aspect, i32)> {
    machine::load::<Alembic>(nbt)?.contents()
}

/// Makes flux of what broken alembics held. Call it once per tick of the level, before the aura's.
pub fn tick(host: &mut dyn ServerHost) {
    for (pos, (aspect, amount)) in GONE.ready(host, &SPILLS) {
        let centre = pos.map(|at| f64::from(at) + 0.5);
        let spilled = [(aspect, amount)].into_iter().collect();
        aura::spill_flux(host, centre, &spilled);
    }
}

fn side(face: Direction) -> Side {
    match face {
        Direction::Down => Side::Down,
        Direction::Up => Side::Up,
        Direction::North => Side::North,
        Direction::South => Side::South,
        Direction::West => Side::West,
        Direction::East => Side::East,
    }
}

fn label(side: Side) -> &'static str {
    match side {
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
        _ => "north",
    }
}

struct AlembicBlock;

#[mod_api::horizon_part]
impl BlockPart for AlembicBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let crucible = |pos| {
            let state = level.block_state(pos);
            state.and_then(|state| level.state_block(state)) == Some(CRUCIBLE)
        };
        let BlockPos { x, y, z } = event.context.pos;
        let hit = event.context.hit_pos;
        let clicked = if event.context.replace_clicked {
            Clicked::Replaceable
        } else if crucible([hit.x, hit.y, hit.z]) {
            Clicked::Crucible
        } else {
            Clicked::Other
        };
        let toward = placement(clicked, side(event.context.face), |side| {
            let [dx, dy, dz] = side.offset();
            crucible([x + dx, y + dy, z + dz])
        });
        let states = level.block_states();
        Some(toward.and_then(|side| event.state.with(&states, "facing", label(side)).ok()))
    }
}

struct AlembicEntity;

#[mod_api::horizon_part]
impl BlockPart for AlembicEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for AlembicEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// The clients get all of it, for what draws the contents.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if let Some((aspect, amount)) = contents(&event.entity.nbt) {
            let BlockPos { x, y, z } = event.pos;
            removed::save(level, &SPILLS, [x, y, z], (aspect, amount));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_alembics_spill_once_also_after_a_reload() {
        let [fire, power] = [(Aspect::Fire, 9), (Aspect::Power, 16)];
        removed::tests::saved_until_its_part_ticks(&SPILLS, fire, power);
    }
}
