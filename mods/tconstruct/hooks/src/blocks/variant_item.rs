use mod_api::*;
use rekkit_hooks::Game;

const AIR: &str = "minecraft:air";
const ITEMS: [&str; 49] = [
    "tconstruct:speed_block_1",
    "tconstruct:speed_block_2",
    "tconstruct:speed_block_3",
    "tconstruct:speed_block_4",
    "tconstruct:speed_block_5",
    "tconstruct:speed_block_6",
    "tconstruct:speed_slab_1",
    "tconstruct:speed_slab_2",
    "tconstruct:speed_slab_3",
    "tconstruct:speed_slab_4",
    "tconstruct:speed_slab_5",
    "tconstruct:speed_slab_6",
    "tconstruct:multi_brick_1",
    "tconstruct:multi_brick_2",
    "tconstruct:multi_brick_3",
    "tconstruct:multi_brick_4",
    "tconstruct:multi_brick_5",
    "tconstruct:multi_brick_6",
    "tconstruct:multi_brick_7",
    "tconstruct:multi_brick_8",
    "tconstruct:multi_brick_9",
    "tconstruct:multi_brick_10",
    "tconstruct:multi_brick_11",
    "tconstruct:multi_brick_12",
    "tconstruct:multi_brick_13",
    "tconstruct:multi_brick_14",
    "tconstruct:multi_brick_15",
    "tconstruct:multi_brick_fancy_1",
    "tconstruct:multi_brick_fancy_2",
    "tconstruct:multi_brick_fancy_3",
    "tconstruct:multi_brick_fancy_4",
    "tconstruct:multi_brick_fancy_5",
    "tconstruct:multi_brick_fancy_6",
    "tconstruct:multi_brick_fancy_7",
    "tconstruct:multi_brick_fancy_8",
    "tconstruct:multi_brick_fancy_9",
    "tconstruct:multi_brick_fancy_10",
    "tconstruct:multi_brick_fancy_11",
    "tconstruct:multi_brick_fancy_12",
    "tconstruct:multi_brick_fancy_13",
    "tconstruct:multi_brick_fancy_14",
    "tconstruct:multi_brick_fancy_15",
    "tconstruct:multi_brick_metal_1",
    "tconstruct:multi_brick_metal_2",
    "tconstruct:multi_brick_metal_3",
    "tconstruct:multi_brick_metal_4",
    "tconstruct:multi_brick_metal_5",
    "tconstruct:multi_brick_metal_6",
    "tconstruct:multi_brick_metal_7",
];

#[derive(Clone, Copy)]
struct VariantItem {
    item: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for VariantItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != self.item {
            return None;
        }
        let (block, variant) = self.item.rsplit_once('_')?;
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        if game.native_block(event.pos) == AIR || game.native_block(at) != AIR {
            return None;
        }
        if !game.set_block_with(at, block, &[("variant", variant)]) {
            return None;
        }
        game.consume_held();
        game.answer()
    }
}

pub(crate) fn register(registrar: &mut dyn Registrar) {
    for item in ITEMS {
        let key = registrar.item_key(item);
        registrar.item_part(key, VariantItem { item });
    }
}
