use blood_magic::reagent::{self, Routes};
use mod_api::*;
use rekkit_hooks::machine;
use rekkit_hooks::model_box::block_box;

const RELAY: &str = "blood_magic:alchemy_relay";
const QUAD: &str = "blood_magic:block/simple_trans_circle";
const CENTRE: [f32; 3] = [0.5; 3];
const CALCINATOR: &str = "blood_magic:alchemic_calcinator";
const BELLJAR: &str = "blood_magic:crystal_belljar";

const REAGENT: &str = "blood_magic:block/reagent";

pub(super) const SHOWN: &str = "Shown";
pub(super) const HIDDEN: i32 = -1;

pub(super) const LINKS: &str = "Links";

pub(super) fn links(nbt: &Compound) -> Routes {
    machine::get(nbt, LINKS).unwrap_or_default()
}

pub(super) fn shown(nbt: &Compound) -> Option<i32> {
    match nbt.get(&SHOWN.into()) {
        Some(Tag::Int(colour)) => Some(*colour),
        _ => None,
    }
}

fn contents(draw: &mut dyn BlockEntityDrawContext, low: [f32; 3], high: [f32; 3], tint: u32) {
    let [_, sides @ ..] = block_box(low, high);
    for (corners, uv) in sides {
        draw.quad(REAGENT, corners, uv, tint);
    }
}

pub struct RelayLook {
    pub dust: ParticleKey,
}

#[mod_api::horizon_part]
impl BlockPart for RelayLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for RelayLook {
    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let links = links(&event.entity.nbt);
        if links.targets.is_empty() {
            return;
        }
        let held = host.local_held_stack(Hand::Main);
        if !held.is_some_and(|held| super::reagent::shows_beams(&held.item().id(&*host))) {
            return;
        }
        let (Some(clock), Some(level)) = (host.clock(), host.client_session().client_level())
        else {
            return;
        };
        for (reagent, offset) in links.each() {
            let Some(along) = reagent::beam_at(offset, clock.game_time) else {
                continue;
            };
            let target = std::array::from_fn(|i| event.pos[i] + offset[i]);
            let target = level.block(&*host, target);
            if !target.is_some_and(|block| super::reagent::is_reagent_block(&block.id(&*host))) {
                continue;
            }
            let at = std::array::from_fn(|i| f64::from(event.pos[i]) + along[i]);
            let colour = reagent.colour().map(|channel| f32::from(channel) / 255.0);
            host.add_particle(&ParticleOptions::dust(self.dust, colour, 1.0), at, [0.0; 3]);
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(state) = host.block_state_string(event.state) else {
            return;
        };
        let colour = shown(&event.entity.nbt);
        let tint = u32::try_from(colour.unwrap_or(HIDDEN)).ok();
        if let Some(tint) = tint {
            if state.starts_with(BELLJAR) {
                contents(event.draw, [0.25, 0.125, 0.25], [0.75; 3], tint);
            } else if state.starts_with(CALCINATOR) {
                let (low, high) = ([0.0625, 0.5625, 0.0625], [0.9375, 0.8125, 0.9375]);
                contents(event.draw, low, high, tint);
            }
        }
        if !state.starts_with(RELAY) {
            return;
        }

        let [x, y, z] = event.pos.map(|v| v as f32);
        let key1 = x * 54.0 - y * 38.72 + z * 10.432;
        let key2 = x * 21.43 - y * 9.96 + z * 12.8;
        let spin = event.draw.game_time() as f32 / 3.0;
        let draw = &mut *event.draw;
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], spin, CENTRE);
        draw.rotate_about([0.0, 0.0, 1.0], key1, CENTRE);
        draw.rotate_about([1.0, 0.0, 0.0], key2, CENTRE);

        let corners = [
            [0.0, 0.5, 0.0],
            [1.0, 0.5, 0.0],
            [1.0, 0.5, 1.0],
            [0.0, 0.5, 1.0],
        ];
        draw.quad(QUAD, corners, [0.0, 0.0, 16.0, 16.0], tint.unwrap_or(0));
        draw.pop();
    }
}
