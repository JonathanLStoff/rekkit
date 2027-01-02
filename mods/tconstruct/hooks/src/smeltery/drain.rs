use super::{DRAIN, MASTER};
use mod_api::*;
use rekkit_hooks::{Game, machine};

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("smeltery_drain")
        .blocks(&["smeltery_drain"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, DrainBlock) {
        log::error!("{DRAIN}: {error:?}");
    }
    r.block_entity_capability_before_game(&FLUIDS, &entity, |_, at| Some(Box::new(Through(at))));
}

struct Through(BlockSide);

impl Through {
    fn master(
        &self,
        host: &mut dyn ServerHost,
    ) -> Option<Capability<dyn ResourceHandler<FluidResource>>> {
        let master: [i32; 3] = {
            let mut game = Game::at(host, self.0.level);
            game.native_with_mod_block_entity(self.0.pos, |other| machine::get(&other.nbt, MASTER))
                .flatten()?
        };
        self.0.level.capability(host, &FLUIDS, master, None)
    }
}

impl ResourceHandler<FluidResource> for Through {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.master(host).map_or(0, |tank| tank.size(host))
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<FluidResource> {
        self.master(host)?.resource(host, index)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.master(host).map_or(0, |tank| tank.amount(host, index))
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, fluid: &FluidResource) -> u32 {
        self.master(host)
            .map_or(0, |tank| tank.capacity(host, index, fluid))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        self.master(host)
            .map_or(0, |tank| tank.insert(host, tx, index, fluid, amount))
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        self.master(host)
            .map_or(0, |tank| tank.extract(host, tx, index, fluid, amount))
    }
}

struct DrainBlock;

#[mod_api::horizon_part]
impl BlockPart for DrainBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for DrainBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}
