//! How a block in flight looks: the block it was, in its state, full size and never turned.
//!
//! A renderer has no host. So each client tick reads the synced states of all blocks in flight
//! into `LOOKS`, where the renderer finds its entity.

use crate::flying_block::{KIND, carried_state, is_flying_block};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

/// Beyond any place an entity can be, up, down or across.
const EVERYWHERE: f64 = 1.0e9;

/// From the entity's feet to the block's lower north-west corner. The block is larger than the
/// entity's 0.925 box, and their middles meet.
const CORNER: [f32; 3] = [-0.5, -0.0375, -0.5];

/// The blocks in flight at the last tick, by the entity's network id.
static LOOKS: LazyLock<Mutex<HashMap<u32, Drawn>>> = LazyLock::new(Mutex::default);

fn looks() -> MutexGuard<'static, HashMap<u32, Drawn>> {
    LOOKS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the renderer is to draw.
struct Drawn {
    key: BlockKey,
    block: Block,
}

/// Replaces the whole map: an entity that is gone drops out, and a key is only good for the
/// load it came from.
pub fn client_tick(host: &dyn ClientHost) {
    let seen = in_flight(host);
    *looks() = seen;
}

fn in_flight(host: &dyn ClientHost) -> HashMap<u32, Drawn> {
    host.client_session()
        .client_level()
        .and_then(|level| level.entities_in(host, [-EVERYWHERE; 3], [EVERYWHERE; 3]))
        .unwrap_or_default()
        .into_iter()
        .filter(|&entity| is_flying_block(host, entity))
        .filter_map(|entity| {
            // None in the first ticks, before the sync arrives.
            let block = Block::read(&carried_state(host, entity)?)?;
            let key = host.block_key(&block.name)?;
            Some((entity.id(), Drawn { key, block }))
        })
        .collect()
}

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.into(), Arc::new(Look));
}

struct Look;

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let looks = looks();
        // Not there in its first frames, until a tick has seen it.
        let Some(Drawn { key, block }) = looks.get(&entity.id) else {
            return Ok(());
        };
        let properties: Vec<(&str, &str)> = block
            .properties
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        draw.translate(CORNER);
        if draw.block(*key, &properties) {
            Ok(())
        } else {
            Err(format!("{KIND}: {} cannot be drawn", block.name))
        }
    }
}

/// A block state as the renderer asks for it.
#[derive(Debug, PartialEq)]
struct Block {
    name: String,
    properties: Vec<(String, String)>,
}

impl Block {
    /// Reads a state as a structure file has it. None without a name or with a property that
    /// is no text.
    fn read(state: &Compound) -> Option<Self> {
        let properties = match state.get(&"Properties".into()) {
            Some(Tag::Compound(properties)) => properties
                .iter()
                .map(|(key, value)| Some((key.to_string().ok()?, text(value)?)))
                .collect::<Option<_>>()?,
            Some(_) => return None,
            None => Vec::new(),
        };
        Some(Self {
            name: text(state.get(&"Name".into())?)?,
            properties,
        })
    }
}

fn text(tag: &Tag) -> Option<String> {
    match tag {
        Tag::String(value) => value.to_string().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(name: &str, properties: &[(&str, &str)]) -> Compound {
        let mut state = Compound::new();
        state.insert("Name".into(), Tag::String(name.into()));
        if !properties.is_empty() {
            let properties = properties
                .iter()
                .map(|&(key, value)| (key.into(), Tag::String(value.into())))
                .collect();
            state.insert("Properties".into(), Tag::Compound(properties));
        }
        state
    }

    /// `properties` are in the order of their names.
    fn comes_back(name: &str, properties: &[(&str, &str)]) {
        let mut block = Block::read(&state(name, properties)).unwrap();
        block.properties.sort();
        let expected: Vec<(String, String)> = properties
            .iter()
            .map(|&(key, value)| (key.into(), value.into()))
            .collect();
        assert_eq!(block.name, name);
        assert_eq!(block.properties, expected);
    }

    #[test]
    fn a_block_without_properties_comes_back() {
        comes_back("minecraft:stone", &[]);
    }

    #[test]
    fn a_chest_keeps_its_facing() {
        comes_back(
            "minecraft:chest",
            &[
                ("facing", "east"),
                ("type", "single"),
                ("waterlogged", "false"),
            ],
        );
    }

    #[test]
    fn a_slab_keeps_its_half() {
        comes_back(
            "minecraft:stone_slab",
            &[("type", "top"), ("waterlogged", "false")],
        );
    }

    #[test]
    fn what_is_no_state_is_refused() {
        assert_eq!(Block::read(&Compound::new()), None);
        let mut odd = state("minecraft:chest", &[]);
        odd.insert("Properties".into(), Tag::Byte(1));
        assert_eq!(Block::read(&odd), None);
    }

    #[test]
    fn its_middle_is_the_middle_of_the_entity() {
        let middle = CORNER.map(|corner| corner + 0.5);
        for (actual, expected) in middle.into_iter().zip([0.0, 0.4625, 0.0]) {
            assert!((actual - expected).abs() < 1.0e-6, "{middle:?}");
        }
    }
}
