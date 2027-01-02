use mod_api::*;
use rekkit_hooks::{Game, machine};

const CHANNEL: &str = "tconstruct:casting_channel";
const CAPACITY: u32 = 432;
const MOVE: u32 = 144;
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";
const OUTPUTS: &str = "outputs";
const CURSOR: &str = "cursor";
const SIDES: [&str; 5] = ["down", "north", "south", "east", "west"];

fn offset(side: &str) -> Option<[i32; 3]> {
    match side {
        "down" => Some([0, -1, 0]),
        "north" => Some([0, 0, -1]),
        "south" => Some([0, 0, 1]),
        "west" => Some([-1, 0, 0]),
        "east" => Some([1, 0, 0]),
        _ => None,
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("casting_channel")
        .blocks(&["casting_channel"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ChannelBlock) {
        log::error!("{CHANNEL}: {error:?}");
    }
    r.block_entity_capability_before_game(&FLUIDS, &entity, move |_, at| {
        Some(Box::new(ChannelTank { side: at }))
    });
    let block = r.block_key(CHANNEL);
    r.block_part(block, ChannelUse);
}

fn read(host: &mut dyn ServerHost, side: &BlockSide) -> (Option<String>, u32) {
    let mut game = Game::at(host, side.level);
    game.native_with_mod_block_entity(side.pos, |other| {
        (
            machine::get::<Option<String>>(&other.nbt, FLUID).flatten(),
            machine::get::<u32>(&other.nbt, AMOUNT).unwrap_or(0),
        )
    })
    .unwrap_or_default()
}

struct ChannelTank {
    side: BlockSide,
}

impl ResourceHandler<FluidResource> for ChannelTank {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let fluid = read(host, &self.side).0?;
        let key = host.fluid_key(&fluid)?;
        Some(FluidResource::of(&FluidStack::new(key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        read(host, &self.side).1
    }

    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        CAPACITY
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(name) = fluid.fluid().key().map(|key| key.id(host)) else {
            return 0;
        };
        let mut game = Game::at(host, self.side.level);
        let mut took = 0;
        game.native_with_mod_block_entity(self.side.pos, |other| {
            let held = machine::get::<Option<String>>(&other.nbt, FLUID).flatten();
            let have = machine::get::<u32>(&other.nbt, AMOUNT).unwrap_or(0);
            if held.as_deref().is_some_and(|h| h != name) {
                return;
            }
            took = amount.min(CAPACITY.saturating_sub(have));
            if took == 0 {
                return;
            }
            machine::put(&mut other.nbt, FLUID, &Some(name.clone()));
            machine::put(&mut other.nbt, AMOUNT, &(have + took));
        });
        took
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

fn cycle(game: &mut Game, pos: [i32; 3]) {
    game.native_with_mod_block_entity(pos, |other| {
        let cursor = machine::get::<u32>(&other.nbt, CURSOR).unwrap_or(0) as usize % SIDES.len();
        let side = SIDES[cursor].to_string();
        let mut outputs = machine::get::<Vec<String>>(&other.nbt, OUTPUTS).unwrap_or_default();
        match outputs.iter().position(|held| *held == side) {
            Some(index) => {
                outputs.remove(index);
            }
            None => outputs.push(side),
        }
        machine::put(&mut other.nbt, OUTPUTS, &outputs);
        machine::put(&mut other.nbt, CURSOR, &((cursor + 1) % SIDES.len()));
    });
    game.sync(pos);
}

struct ChannelUse;

#[mod_api::horizon_part]
impl BlockPart for ChannelUse {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?;
        if game.stack(held).item == CHANNEL {
            return None;
        }
        cycle(&mut game, event.click.pos);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        log::info!(
            "{CHANNEL}: use_without_item at {:?} held={}",
            event.click.pos,
            event.click.stack.is_some()
        );
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let mut game = Game::new(host)?;
        cycle(&mut game, event.click.pos);
        Some(InteractionResult::Success)
    }
}

struct ChannelBlock;

#[mod_api::horizon_part]
impl BlockPart for ChannelBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChannelBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        let outputs: Vec<String> = SIDES.iter().map(|side| side.to_string()).collect();
        machine::put(&mut nbt, OUTPUTS, &outputs);
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let fluid = machine::get::<Option<String>>(&event.entity.nbt, FLUID).flatten();
        let mut amount = machine::get::<u32>(&event.entity.nbt, AMOUNT).unwrap_or(0);
        let outputs = machine::get::<Vec<String>>(&event.entity.nbt, OUTPUTS).unwrap_or_default();
        if let Some(fluid) = fluid.as_ref().filter(|_| amount > 0) {
            let targets: Vec<[i32; 3]> = outputs
                .iter()
                .filter_map(|side| offset(side))
                .map(|step| [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]])
                .collect();
            if !targets.is_empty() {
                let share = (amount.min(MOVE) / targets.len() as u32).max(1);
                for target in targets {
                    let give = share.min(amount);
                    if give == 0 {
                        break;
                    }
                    let pushed = game.fill_fluid(target, None, fluid, give, true);
                    amount = amount.saturating_sub(pushed);
                }
            }
        }
        let fluid = if amount == 0 { None } else { fluid };
        machine::put(&mut event.entity.nbt, FLUID, &fluid);
        machine::put(&mut event.entity.nbt, AMOUNT, &amount);
    }
}
