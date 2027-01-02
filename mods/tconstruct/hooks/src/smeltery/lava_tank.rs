use super::LAVA_TANK;
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_hooks::{Game, bridge, game, machine};
use std::collections::HashMap;

const CAPACITY_MB: u32 = 4000;
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";
const LAVA: &str = "minecraft:lava";
const LAVA_BUCKET: &str = "minecraft:lava_bucket";
const BUCKET: &str = "minecraft:bucket";
const BUCKET_MB: u32 = 1000;

pub fn register(r: &mut dyn Registrar) {
    game::remember(LAVA_TANK, r.item_key(LAVA_TANK));
    let block = r.block_key(LAVA_TANK);
    let entity = r
        .block_entity_type("lava_tank")
        .blocks(&["lava_tank"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, LavaBlock) {
        log::error!("{LAVA_TANK}: {error:?}");
    }
    let mut own = ModFluidTanks::default();
    own.tanks = vec![CAPACITY_MB as i32];
    own.inputs = vec![0];
    own.outputs = vec![0];
    own.faces = std::array::from_fn(|_| vec![0]);
    r.block_fluids(&block, own);
}

fn read(nbt: &Compound) -> (Option<String>, u32) {
    let tank = machine::tank(nbt, 0, CAPACITY_MB);
    (tank.fluid_id().map(str::to_string), tank.amount_mb())
}

fn write(nbt: &mut Compound, fluid: &str, mb: u32) {
    let mut tank = FluidTank::new(CAPACITY_MB);
    tank.contents = Some(FluidStack::new(fluid, mb));
    machine::set_tanks(nbt, &[&tank]);
}

fn swap_held(game: &mut Game<'_>, item: &str) {
    game.consume_held();
    game.give(&game::Stack {
        item: item.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    });
}

struct LavaBlock;

#[mod_api::horizon_part]
impl BlockPart for LavaBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        match game.stack(held).item.as_str() {
            LAVA_BUCKET => {
                if game.fill_fluid(pos, None, LAVA, BUCKET_MB, false) == BUCKET_MB {
                    game.fill_fluid(pos, None, LAVA, BUCKET_MB, true);
                    swap_held(&mut game, BUCKET);
                }
            }
            BUCKET => {
                if let Some((fluid, came)) = game.drain_fluid(pos, Direction::Up, BUCKET_MB, false)
                    && fluid == LAVA
                    && came == BUCKET_MB
                {
                    game.drain_fluid(pos, Direction::Up, BUCKET_MB, true);
                    swap_held(&mut game, LAVA_BUCKET);
                }
            }
            _ => return None,
        }
        Some(InteractionResult::Success)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let data = bridge::custom_data(stack);
        let (Some(fluid), Some(mb)) = (data.get(FLUID), data.get(AMOUNT)) else {
            return;
        };
        let Ok(mb) = mb.parse::<u32>() else {
            return;
        };
        let fluid = fluid.clone();
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                write(&mut entity.nbt, &fluid, mb.min(CAPACITY_MB));
            });
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LavaBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let (fluid, mb) = read(&event.entity.nbt);
        let Some(key) = game::known_key(LAVA_TANK) else {
            return;
        };
        let item = game::Stack {
            item: LAVA_TANK.to_string(),
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(mut stack) = game::build(key, &item) else {
            return;
        };
        if let (Some(fluid), 1..) = (fluid, mb) {
            let entries = HashMap::from([
                (FLUID.to_string(), fluid),
                (AMOUNT.to_string(), mb.to_string()),
            ]);
            bridge::set_custom_data(&mut stack, &entries, None);
        }
        event.drops.push(stack);
    }
}
