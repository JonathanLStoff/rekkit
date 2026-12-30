//! The crystal core (`TileCrystalCore`): its tick on the server, and its spin and runes on the client.
//!
//! The wand that builds a node magnet asks [`get`] whether the core is active already, and calls [`activate`].

use std::sync::OnceLock;

use super::crystal_cluster;
use crate::glue::aura;
use crate::glue::client::{particle_block, particles};
use mod_api::*;
use rekkit_hooks::Game;
use tc::aura::node::NodeChange;
use tc::crystal_core::{
    Around, BLOCK, Core, PILLARS, RANGE, RUNE_TICKS, SPARKLE_ODDS, Spins, centre, is_pillar,
    rune_color,
};

/// The cores this client sees, for the renderer: `SPINS.get(pos)` has the speed, the rotation and the node.
pub static SPINS: Spins<BlockEntityRef> = Spins::new();

static OURS: OnceLock<BlockKey> = OnceLock::new();

// Saved as the original names them.
const ACTIVE: &str = "active";
const SPEED: &str = "speed";
/// The node's key, or -1.
const NODE: &str = "node";

pub fn register(r: &mut dyn Registrar) {
    let _ = OURS.set(r.block_key(BLOCK));
    let entity = r.block_entity_type("crystal_core");
    let entity = entity.blocks(&["crystal_core"]).build();
    if let Err(error) = r.block_entity_part(&entity, CoreBlock) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// `block_animate_tick`: now and then a sparkle of any colour, as much higher as the core floats.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    if OURS.get() != Some(&event.state.block()) {
        return;
    }
    if event.random.next_int_bound(SPARKLE_ODDS) == Ok(0) {
        let speed = SPINS.get(event.pos).map_or(0.0, |spin| spin.core.speed);
        crystal_cluster::sparkle(host, event.pos, speed, None);
    }
}

/// The core at `pos`; none if none stands there.
pub fn get(game: &mut Game, pos: [i32; 3]) -> Option<Core> {
    edit(game, pos, |core| *core)
}

/// Starts the core at `pos`; false if none stands there. It does not check the magnet, but stops by itself
/// once it is at speed and a pillar is not whole.
pub fn activate(game: &mut Game, pos: [i32; 3]) -> bool {
    edit(game, pos, |core| core.active = true).is_some()
}

/// Runs `f` on the core at `pos`. A change is saved and sent to the clients. Not for its own tick, when its
/// block entity is out of the world.
fn edit<R>(game: &mut Game, pos: [i32; 3], f: impl FnOnce(&mut Core) -> R) -> Option<R> {
    if game.native_block(pos) != BLOCK {
        return None;
    }
    let (out, changed) = game.native_with_mod_block_entity(pos, |entity| {
        let before = load(&entity.nbt);
        let mut core = before;
        let out = f(&mut core);
        if core != before {
            save(&mut entity.nbt, &core);
        }
        (out, core != before)
    })?;
    if changed {
        game.sync(pos);
    }
    Some(out)
}

fn load(nbt: &Compound) -> Core {
    Core {
        active: matches!(nbt.get(&ACTIVE.into()), Some(Tag::Byte(on)) if *on != 0),
        speed: match nbt.get(&SPEED.into()) {
            Some(Tag::Float(bits)) => f32::from_bits(*bits),
            _ => 0.0,
        },
        node: match nbt.get(&NODE.into()) {
            Some(Tag::Int(key)) => u32::try_from(*key).ok(),
            _ => None,
        },
    }
}

/// Plain tags, so that `data get block` finds each by its name.
fn save(nbt: &mut Compound, core: &Core) {
    let node = core.node.and_then(|key| i32::try_from(key).ok());
    nbt.insert(ACTIVE.into(), Tag::Byte(i8::from(core.active)));
    nbt.insert(SPEED.into(), Tag::Float(core.speed.to_bits()));
    nbt.insert(NODE.into(), Tag::Int(node.unwrap_or(-1)));
}

struct InGame<'a> {
    game: Game<'a>,
    pos: [i32; 3],
}

impl Around for InGame<'_> {
    /// A pillar in a chunk that is not loaded counts as whole: it may load later than the core's.
    fn pillars_stand(&self) -> bool {
        PILLARS.iter().all(|offset| {
            let at = std::array::from_fn(|i| self.pos[i] + offset[i]);
            !self.game.level.is_loaded(&*self.game.host, at)
                || is_pillar(&self.game.native_block(at))
        })
    }

    fn node_at(&mut self, key: u32) -> Option<[f64; 3]> {
        aura::node(self.game.host, key).map(|node| node.pos)
    }

    fn closest_node(&mut self) -> Option<u32> {
        aura::closest(self.game.host, centre(self.pos), RANGE)
    }

    fn take_vis(&mut self) {
        aura::draw_vis(self.game.host, centre(self.pos), 1, true);
    }

    fn move_node(&mut self, key: u32, by: [f32; 3]) {
        let change = NodeChange {
            motion: by,
            ..NodeChange::default()
        };
        aura::change(self.game.host, key, &change);
    }
}

struct CoreBlock;

#[mod_api::horizon_part]
impl BlockPart for CoreBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for CoreBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        save(&mut nbt, &Core::default());
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut core = load(&event.entity.nbt);
        if core.rests() {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let mut around = InGame { game, pos };
        // `data` is not saved, as the count was not.
        event.entity.data.resize(1, 0);
        let tell = core.tick(pos, &mut event.entity.data[0], &mut around);
        save(&mut event.entity.nbt, &core);
        if tell {
            around.game.sync(pos);
        }
    }

    /// The clients get all of it and go on from there by themselves.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        let Some(pos) = event.entity.position(host) else {
            return;
        };
        let alive = |of: &BlockEntityRef| of.position(host).is_some();
        let sent = load(event.tag);
        SPINS.edit(pos, event.entity, alive, || sent, |spin| spin.core = sent);
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let entity = event.block_entity;
        let alive = |of: &BlockEntityRef| of.position(&*host).is_some();
        let sent = || {
            let nbt = entity.data(&*host);
            nbt.as_ref().map(load).unwrap_or_default()
        };
        let lit = SPINS.edit(event.pos, entity, alive, sent, |spin| spin.tick());
        if let Some(offset) = lit {
            let pillar = std::array::from_fn(|i| event.pos[i] + offset[i]);
            let color = rune_color(particles::draws());
            particle_block::block_runes(&*host, pillar, color, RUNE_TICKS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_keeps_it_under_the_names_of_the_original() {
        let core = Core {
            active: true,
            speed: 0.95,
            node: Some(7),
        };
        let mut nbt = Compound::default();
        save(&mut nbt, &core);
        assert_eq!(nbt.get(&"active".into()), Some(&Tag::Byte(1)));
        let speed = Tag::Float(0.95_f32.to_bits());
        assert_eq!(nbt.get(&"speed".into()), Some(&speed));
        assert_eq!(nbt.get(&"node".into()), Some(&Tag::Int(7)));
        assert_eq!(load(&nbt), core);
    }

    #[test]
    fn a_new_one_rests_without_a_node() {
        let mut nbt = Compound::default();
        assert_eq!(load(&nbt), Core::default());
        save(&mut nbt, &Core::default());
        assert_eq!(nbt.get(&"active".into()), Some(&Tag::Byte(0)));
        assert_eq!(nbt.get(&"node".into()), Some(&Tag::Int(-1)));
        assert!(load(&nbt).rests());
    }
}
