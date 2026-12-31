use super::{BUFFER, FAUCET, POUR_KEY, facing_of, horizontal};
use mod_api::*;
use rekkit_hooks::{Game, machine};

const POUR: u32 = 6;
const TAKE: u32 = 144;

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("faucet").blocks(&["faucet"]).build();
    if let Err(error) = r.block_entity_part(&entity, FaucetBlock) {
        log::error!("{FAUCET}: {error:?}");
    }
    let block = r.block_key(FAUCET);
    r.block_part(block, FaucetSwitch);
}

struct FaucetSwitch;

#[mod_api::horizon_part]
impl BlockPart for FaucetSwitch {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?;
        game.native_with_mod_block_entity(event.click.pos, |other| {
            let on = !machine::get::<bool>(&other.nbt, POUR_KEY).unwrap_or(false);
            machine::put(&mut other.nbt, POUR_KEY, &on);
        })?;
        game.sync(event.click.pos);
        Some(InteractionResult::Success)
    }
}

struct FaucetBlock;

#[mod_api::horizon_part]
impl BlockPart for FaucetBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for FaucetBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let Some((outward, source_side)) = facing_of(&game, pos).and_then(|name| horizontal(&name))
        else {
            return;
        };
        let source = [pos[0] + outward[0], pos[1], pos[2] + outward[2]];
        let below = [pos[0], pos[1] - 1, pos[2]];
        let mut buffer = machine::get::<Option<(String, u32)>>(&event.entity.nbt, BUFFER).flatten();
        let mut pouring = machine::get::<bool>(&event.entity.nbt, POUR_KEY).unwrap_or(false);
        let powered = game.native_neighbor_signal(pos) > 0;
        if powered || pouring {
            if buffer.is_none() {
                buffer = game.drain_fluid(source, source_side, TAKE, true);
            }
            let mut moved = 0;
            if let Some((fluid, amount)) = buffer.take() {
                let pushed = game.fill_fluid(below, None, &fluid, amount.min(POUR), true);
                moved = pushed;
                let left = amount.saturating_sub(pushed);
                if left > 0 {
                    buffer = Some((fluid, left));
                }
            }
            if !powered && moved == 0 {
                pouring = false;
            }
        }
        machine::put(&mut event.entity.nbt, BUFFER, &buffer);
        machine::put(&mut event.entity.nbt, POUR_KEY, &pouring);
    }
}
