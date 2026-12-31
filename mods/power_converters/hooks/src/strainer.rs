use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game;

const WATER: &str = "minecraft:water";
const STRAINER: &str = "power_converters:water_strainer";
const HOPS: usize = 16;

type Tank = Capability<dyn ResourceHandler<FluidResource>>;

pub fn register(r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
    r.block_entity_capability_before_game(&FLUIDS, entity, |_, at| {
        let face = at.side?;
        let side = Side::ALL.into_iter().find(|&s| game::face(s) == face)?;
        Some(Box::new(Pass {
            level: at.level,
            pos: at.pos,
            side,
        }))
    });
}

struct Pass {
    level: LevelRef,
    pos: [i32; 3],
    side: Side,
}

impl Pass {
    fn own(&self, host: &mut dyn ServerHost) -> Option<Tank> {
        self.level.capability(host, &FLUIDS, self.pos, None)
    }

    fn beyond(&self, host: &mut dyn ServerHost) -> Option<Tank> {
        let [dx, dy, dz] = self.side.opposite().offset();
        let mut at = self.pos;
        for _ in 0..HOPS {
            at = [at[0] + dx, at[1] + dy, at[2] + dz];
            let strainer = self
                .level
                .block(&*host, at)
                .is_some_and(|block| block.id(&*host) == STRAINER);
            if !strainer {
                return self
                    .level
                    .capability(host, &FLUIDS, at, Some(game::face(self.side)));
            }
        }
        None
    }
}

impl ResourceHandler<FluidResource> for Pass {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        self.own(host)?.resource(host, 0)
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        self.own(host).map_or(0, |tank| tank.amount(host, 0))
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, fluid: &FluidResource) -> u32 {
        self.own(host)
            .map_or(0, |tank| tank.capacity(host, 0, fluid))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(water) = host.fluid_key(WATER) else {
            return 0;
        };
        if fluid.matches(&FluidStack::new(water, 1)) {
            return self
                .own(host)
                .map_or(0, |tank| tank.insert(host, tx, 0, fluid, amount));
        }
        self.beyond(host)
            .map_or(0, |beyond| beyond.insert_any(host, tx, fluid, amount))
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
}
