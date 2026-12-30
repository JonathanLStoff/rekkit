//! The aura nodes of new chunks (`ThaumcraftWorldGenerator#generateAura`): one over a temple or witch hut, or
//! else now and then a random one, with obsidian totems under some. `queue.rs` calls the steps once per chunk;
//! the rules are in `tc::worldgen::nodes`.

use std::cell::RefCell;

use mod_api::*;
use rekkit_core::util::XorShift64;
use tc::aura::node::NodeType;
use tc::obsidian_totem::Look;
use tc::worldgen::biomes::{BiomeInfo, biome_info};
use tc::worldgen::nodes::{self, Here, Rarity, Site, Totem};

use super::queue::NewChunk;
use crate::glue::{aura, config};

/// The structures that get a node: desert and jungle temples and witch huts.
const HAS_NODE: &str = "thaumrust_3:has_aura_node";
const TILE: &str = "thaumrust_3:obsidian_tile";
const NETHER: &str = "minecraft:the_nether";

pub fn register(_r: &mut dyn Registrar) {}

/// Puts a node over the temple or witch hut that starts in a new chunk, also in a flat world. True if it made
/// one. The original's finder builds only the structure of the chunk it is asked from, so each gets one node.
pub fn structure_step(host: &mut dyn ServerHost, new: &NewChunk, rng: &mut XorShift64) -> bool {
    let Some([x, z]) = structure_middle(host, new) else {
        return false;
    };
    let Some(surface) = surface(host, x, z) else {
        log::error!("the temple or hut at {x}, {z} gets no aura node: its surface was not read");
        return false;
    };
    let (pos, level) = nodes::structure_node(rng, [x, surface, z]);
    add(host, pos, level, NodeType::Normal)
}

/// The random node of a new chunk that has none from a site or a structure, also in a flat world and in the
/// Nether. True if it made one.
pub fn random_step(host: &mut dyn ServerHost, new: &NewChunk, rng: &mut XorShift64) -> bool {
    let config = config::current(host.config_files());
    let rarity = Rarity {
        node: config.node_rarity,
        special: config.special_node_rarity,
    };
    let site = InGame {
        level: new.level,
        host: RefCell::new(&mut *host),
    };
    let Some(node) = nodes::place(rng, &site, new.chunk, rarity) else {
        return false;
    };
    if let Some(totem) = node.totem
        && new.totems
    {
        build(host, new.level, totem);
    }
    add(host, node.pos, node.level, node.kind)
}

/// Registers a node in the middle of a block.
fn add(host: &mut dyn ServerHost, pos: [i32; 3], level: u16, kind: NodeType) -> bool {
    let middle = pos.map(|c| f64::from(c) + 0.5);
    aura::add_node(host, level.into(), kind, middle).is_some()
}

/// The column in the middle of the first piece of the chunk's temple or hut.
fn structure_middle(host: &dyn ServerHost, new: &NewChunk) -> Option<[i32; 2]> {
    let starts = new.level.structure_starts(host, new.chunk)?;
    let start = starts.iter().find(|start| {
        start.chunk == new.chunk
            && host
                .registry_entry("minecraft:worldgen/structure", &start.structure)
                .and_then(|entry| host.registry_entry_in_tag(&entry, HAS_NODE))
                == Some(true)
    })?;
    let middle = start.pieces.first().and_then(piece_middle);
    Some(middle.unwrap_or(new.chunk.map(|c| c * 16 + 8)))
}

/// The middle column of a structure piece as it is saved (`StructureBoundingBox#getCenterX`, `#getCenterZ`).
fn piece_middle(piece: &Compound) -> Option<[i32; 2]> {
    let Some(Tag::IntArray(bounds)) = piece.get(&"BB".into()) else {
        return None;
    };
    let &[min_x, _, min_z, max_x, _, max_z] = bounds.as_slice() else {
        return None;
    };
    Some([
        min_x + (max_x - min_x + 1) / 2,
        min_z + (max_z - min_z + 1) / 2,
    ])
}

/// The y over the highest block of a column that stops movement or is a fluid, leaves too.
fn surface(host: &dyn ServerHost, x: i32, z: i32) -> Option<i32> {
    let heights = host.surface_heights(host.dimension(), &[(x, z)], Heightmap::MotionBlocking);
    heights.ok()?.first().copied()?
}

/// What the original tells apart, by today's block ids.
fn here(id: &str, is_leaves: impl FnOnce() -> bool) -> Here {
    match id {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Here::Air,
        "minecraft:grass_block" => Here::Grass,
        "minecraft:sand" | "minecraft:dirt" | "minecraft:stone" | "minecraft:netherrack" => {
            Here::Ground
        }
        "minecraft:snow" => Here::Snow,
        "minecraft:short_grass" | "minecraft:fern" => Here::TallGrass,
        _ if is_leaves() => Here::Leaves,
        _ => Here::Other,
    }
}

/// The world around a new chunk. The aura's functions need the host for writing, also to answer.
struct InGame<'a> {
    level: LevelRef,
    host: RefCell<&'a mut dyn ServerHost>,
}

impl Site for InGame<'_> {
    fn here(&self, pos: [i32; 3]) -> Here {
        let host = self.host.borrow();
        // None over the world's top.
        let Some(block) = self.level.block(&**host, pos) else {
            return Here::Air;
        };
        here(&block.id(&**host), || {
            host.block_in_tag(block, "minecraft:leaves") == Some(true)
        })
    }

    fn surface(&self, x: i32, z: i32) -> i32 {
        surface(&**self.host.borrow(), x, z).unwrap_or(0)
    }

    fn aura(&self, x: i32, z: i32) -> u16 {
        // On the surface: today's caves have biomes of their own.
        let y = self.surface(x, z);
        let biome = self.level.biome_at(&**self.host.borrow(), [x, y, z]);
        biome.map_or(BiomeInfo::DEFAULT, |id| biome_info(&id)).aura
    }

    fn node_nearby(&self, pos: [i32; 3], range: i32) -> bool {
        aura::is_nearby(&mut **self.host.borrow_mut(), pos, range, None)
    }

    fn is_nether(&self) -> bool {
        self.host.borrow().dimension() == NETHER
    }
}

/// The blocks of a totem, from the tile up.
fn blocks(totem: Totem) -> Vec<([i32; 3], String)> {
    let [x, y, z] = totem.tile;
    let height = i32::from(totem.height);
    let stack = (1..=height).map(|up| {
        let pos = [x, y + up, z];
        (pos, Look::of(up < height, up > 1, pos).state())
    });
    std::iter::once((totem.tile, TILE.to_string()))
        .chain(stack)
        .collect()
}

fn build(host: &mut dyn ServerHost, level: LevelRef, totem: Totem) {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for (pos, name) in blocks(totem) {
        let Some(state) = host.block_state_id(&name) else {
            log::error!("no block state {name} for the totem at {pos:?}");
            return;
        };
        if let Err(error) = level.set_block(host, pos, state, flags) {
            log::error!("the totem at {pos:?} was not placed: {error:?}");
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_structures_node_is_over_the_middle_of_its_first_piece() {
        let piece =
            |bounds: &[i32]| Compound::from([("BB".into(), Tag::IntArray(bounds.to_vec()))]);
        // A desert temple is 21 blocks wide, a hut 7 by 9.
        assert_eq!(
            piece_middle(&piece(&[160, 64, -320, 180, 78, -300])),
            Some([170, -310])
        );
        assert_eq!(
            piece_middle(&piece(&[-32, 64, 16, -26, 70, 24])),
            Some([-29, 20])
        );
        assert_eq!(piece_middle(&piece(&[1, 2, 3])), None);
        assert_eq!(piece_middle(&Compound::default()), None);
    }

    #[test]
    fn blocks_are_told_apart_as_in_the_original() {
        for (id, expected) in [
            ("minecraft:cave_air", Here::Air),
            ("minecraft:grass_block", Here::Grass),
            ("minecraft:sand", Here::Ground),
            ("minecraft:dirt", Here::Ground),
            ("minecraft:stone", Here::Ground),
            ("minecraft:netherrack", Here::Ground),
            ("minecraft:snow", Here::Snow),
            ("minecraft:snow_block", Here::Other),
            ("minecraft:short_grass", Here::TallGrass),
            ("minecraft:water", Here::Other),
        ] {
            assert_eq!(here(id, || false), expected, "{id}");
        }
        assert_eq!(here("othermod:leaves", || true), Here::Leaves);
    }

    #[test]
    fn a_totem_is_a_tile_with_joined_totems_on_it() {
        let states = |height| {
            let tile = [8, 63, 8];
            blocks(Totem { tile, height })
        };
        let one = states(1);
        assert_eq!(one[0], ([8, 63, 8], TILE.to_string()));
        assert_eq!(one[1], ([8, 64, 8], Look::Single.state()));
        assert_eq!(one.len(), 2);

        let four = states(4);
        assert_eq!(four.len(), 5);
        for (up, (pos, state)) in four.iter().enumerate().skip(1) {
            assert_eq!(*pos, [8, 63 + up as i32, 8]);
            assert_eq!(state.contains("part=top"), up == 4, "{state}");
            assert_eq!(state.contains("part=body"), up < 4, "{state}");
        }
    }
}
