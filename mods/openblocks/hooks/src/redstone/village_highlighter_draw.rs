//! Draws the edges of the sections a powered village highlighter marked. The original draws a
//! box and a cloud of points for each village, coloured by it; sections have one colour.

use mod_api::*;
use ox::redstone::village_highlighter::unpack;
use ox::redstone::village_highlighter_draw::{edges, faces};

use super::village_highlighter::{HIGHLIGHTER, POWERED, SECTIONS};

/// A plain white sprite of the game's (its names have no `minecraft:` here), for the colour to show as it is.
const SPRITE: &str = "block/white_concrete";
const COLOUR: u32 = 0x0017_DD62;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(HIGHLIGHTER);
    r.block_entity_part_on_block(block, Lines);
}

struct Lines;

#[mod_api::horizon_part]
impl BlockPart for Lines {}

#[mod_api::horizon_part]
impl BlockEntityPart for Lines {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        if !state.contains(&format!("{POWERED}=true")) {
            return;
        }
        let Some(Tag::IntArray(sections)) = event.entity.nbt.get(&SECTIONS.into()) else {
            return;
        };
        let draw = &mut *event.draw;
        // The same lines until the block or its sections change.
        draw.keep();
        draw.unlit(true);
        for line in edges(event.pos, &unpack(sections)) {
            for face in faces(line) {
                draw.quad(SPRITE, face, [0.0, 0.0, 1.0, 1.0], COLOUR);
            }
        }
        draw.unlit(false);
    }
}
