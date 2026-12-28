//! How a block in flight looks: the block it was, in its state, full size and never turned.
//!
//! A renderer has no host. So a modifier reads the entity's synced state each frame and hands
//! it over in the render state, and leaves the block's key, which is no `Tag`, in `KEYS`.

use crate::flying_block::{KIND, carried_state};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

/// From the entity's feet to the block's lower north-west corner. The block is larger than the
/// entity's 0.925 box, and their middles meet.
const CORNER: [f32; 3] = [-0.5, -0.0375, -0.5];

/// The keys of the blocks seen in flight, by name; set anew each frame, for a key is only good
/// for the load it came from.
static KEYS: LazyLock<Mutex<HashMap<String, BlockKey>>> = LazyLock::new(Mutex::default);

fn keys() -> MutexGuard<'static, HashMap<String, BlockKey>> {
    KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register_entity_render_state_modifiers(
    event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
) {
    event.modifiers.register(KIND.into(), Arc::new(Carried));
}

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.into(), Arc::new(Look));
}

struct Carried;

impl EntityRenderStateModifier for Carried {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        // None in the first frames, before the sync arrives.
        let Some(state) = carried_state(host, entity) else {
            return Ok(());
        };
        if let Some(block) = Block::read(&state) {
            match host.block_key(&block.name) {
                Some(key) => keys().insert(block.name, key),
                None => keys().remove(&block.name),
            };
        }
        values.set(KIND, Tag::Compound(state));
        Ok(())
    }
}

struct Look;

impl EntityRenderer for Look {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(value) = entity.values.get(KIND) else {
            return Ok(());
        };
        let block = Block::from_tag(value)
            .ok_or_else(|| format!("{KIND} carries no block state: {value:?}"))?;
        let key = keys().get(&block.name).copied();
        let key = key.ok_or_else(|| format!("{KIND}: there is no block {}", block.name))?;
        let properties: Vec<(&str, &str)> = block
            .properties
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        draw.translate(CORNER);
        if draw.block(key, &properties) {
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
    fn from_tag(tag: &Tag) -> Option<Self> {
        match tag {
            Tag::Compound(state) => Self::read(state),
            _ => None,
        }
    }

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

    fn state(name: &str, properties: &[(&str, &str)]) -> Tag {
        let mut state = Compound::new();
        state.insert("Name".into(), Tag::String(name.into()));
        if !properties.is_empty() {
            let properties = properties
                .iter()
                .map(|&(key, value)| (key.into(), Tag::String(value.into())))
                .collect();
            state.insert("Properties".into(), Tag::Compound(properties));
        }
        Tag::Compound(state)
    }

    /// `properties` are in the order of their names.
    fn comes_back(name: &str, properties: &[(&str, &str)]) {
        let mut values = EntityRenderStateValues::default();
        values.set(KIND, state(name, properties));
        let mut block = values.get(KIND).and_then(Block::from_tag).unwrap();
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
        assert_eq!(Block::from_tag(&Tag::Byte(1)), None);
        assert_eq!(Block::from_tag(&Tag::Compound(Compound::new())), None);
    }

    #[test]
    fn its_middle_is_the_middle_of_the_entity() {
        let middle = CORNER.map(|corner| corner + 0.5);
        for (actual, expected) in middle.into_iter().zip([0.0, 0.4625, 0.0]) {
            assert!((actual - expected).abs() < 1.0e-6, "{middle:?}");
        }
    }
}
