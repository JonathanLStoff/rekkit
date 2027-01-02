use crate::{look, options};
use mod_api::*;
use power_converters::{Kind, convert};
use rekkit_hooks::Game;
use rekkit_hooks::eu_machine;
use rekkit_hooks::power::{MjReceiver, MjStore};

const MJ_KEY: &str = "mj";

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ENGINES {
        let name = kind.name();
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Engine(kind)) {
            log::error!("power_converters:{name}: {error:?}");
        }
        eu_machine::joins(r, &entity, eu_machine::nowhere, |_, _| {});
        rekkit_hooks::power::offer(r, &entity, move |_, at| Some(Box::new(Mj { kind, at })));
    }
}

struct Engine(Kind);

#[mod_api::horizon_part]
impl BlockPart for Engine {}

#[mod_api::horizon_part]
impl BlockEntityPart for Engine {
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
        tick(&mut game, event.pos, &mut event.entity.nbt, self.0);
    }
}

struct Mj {
    kind: Kind,
    at: BlockSide,
}

impl MjReceiver for Mj {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let stored = Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |entity| mj_of(&entity.nbt))
            .unwrap_or(0.0);
        let pulse = f64::from(self.kind.pulse_eu());
        MjStore {
            stored,
            capacity: self.kind.capacity_mj(),
            min_in: 1.0,
            max_in: pulse * 5.0,
        }
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        let capacity = self.kind.capacity_mj();
        Game::at(host, self.at.level).native_with_mod_block_entity(self.at.pos, |entity| {
            let stored = (mj_of(&entity.nbt) + mj).min(capacity);
            put_mj(&mut entity.nbt, stored);
        });
    }
}

fn mj_of(nbt: &Compound) -> f64 {
    match nbt.get(&MJ_KEY.into()) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => 0.0,
    }
}

fn put_mj(nbt: &mut Compound, mj: f64) {
    nbt.insert(MJ_KEY.into(), Tag::Double(mj.to_bits()));
}

fn tick(game: &mut Game, pos: [i32; 3], nbt: &mut Compound, kind: Kind) {
    let settings = options::get();
    let pulse = kind.pulse_eu();
    let mj = mj_of(nbt);
    if mj < convert::mj_for(pulse, &settings) {
        return;
    }
    let accepted = look::send(game, pos, pulse);
    if accepted > 0 {
        put_mj(nbt, (mj - convert::mj_for(accepted, &settings)).max(0.0));
    }
}
