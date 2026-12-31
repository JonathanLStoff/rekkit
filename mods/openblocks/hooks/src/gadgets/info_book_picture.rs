//! The turning picture on a page of the info book (`GuiComponentItemStackSpinner`): the thing as an
//! item, whoever draws its block in the world.
//!
//! A screen's scene draws blocks and the block entities on them. So the item is drawn by one on a
//! barrier, a block no one sees; the scene alone has it, no world.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use mod_api::*;
use ox::gadgets::info_book_screen::{LEAN, TURN, TURNING_SIZE};

const UNSEEN: &str = "minecraft:barrier";
const PICTURE: &str = "openblocks:book_picture";
/// From the middle to where the picture may reach: a cube's corners, seen from its edge.
const ROOM: f32 = 30.0;

/// Whether the last scene had something to show.
static SEEN: AtomicBool = AtomicBool::new(false);
/// Whether the log has it already that a picture failed: once is enough, not each frame.
static TOLD: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(UNSEEN);
    r.block_entity_part_on_block(block, Picture);
}

struct Picture;

#[mod_api::horizon_part]
impl BlockPart for Picture {}

#[mod_api::horizon_part]
impl BlockEntityPart for Picture {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if event.entity.id() != PICTURE {
            return;
        }
        let Some(Some(stack)) = event.entity.items.first() else {
            return;
        };
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([0.5; 3]);
        // The original draws all without shades. A block keeps them: a canvas would be a white spot.
        let is_block = host.block_key(&stack.item().id(host)).is_some();
        draw.unlit(!is_block);
        let seen = draw.item(stack, ItemDisplayContext::None, None, 0);
        draw.unlit(false);
        draw.pop();
        SEEN.store(seen, Relaxed);
    }
}

/// Draws `stack` about the point `at`, turned as far as it is after `ticks`.
pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    stack: &ItemStack,
    at: [f32; 2],
    ticks: f64,
) {
    let angle = (ticks * f64::from(TURN) % 360.0) as f32;
    if let Err(why) = scene(host, draw, stack, at, angle) {
        if !TOLD.swap(true, Relaxed) {
            log::error!(
                "the info book's picture of {}: {why}",
                stack.item().id(host)
            );
        }
        // Rather still than none.
        let [x, y] = at.map(|v| v - TURNING_SIZE / 2.0);
        draw.item_stack(stack, [x, y], TURNING_SIZE);
    }
}

fn scene(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    stack: &ItemStack,
    [x, y]: [f32; 2],
    angle: f32,
) -> Result<(), String> {
    let block = host.block_key(UNSEEN).ok_or("no such block")?;
    let state =
        BlockState::of(&host.block_states(), block, &[]).map_err(|error| format!("{error:?}"))?;
    let id = Identifier::parse(PICTURE).map_err(|error| format!("{error:?}"))?;
    let mut entity = SceneBlockEntity::new(id, Default::default());
    entity.fields.items = vec![Some(stack.clone())];
    let scene = Scene::new(vec![SceneBlock::new([0; 3], state, Some(entity))]);
    let view = SceneView::new([0.5; 3], angle, LEAN, TURNING_SIZE);
    SEEN.store(false, Relaxed);
    draw.draw_scene([x - ROOM, y - ROOM, x + ROOM, y + ROOM], &scene, view)
        .map_err(|error| format!("{error:?}"))?;
    if SEEN.load(Relaxed) {
        Ok(())
    } else {
        Err("nothing to see".to_owned())
    }
}
