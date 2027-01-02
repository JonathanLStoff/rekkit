use super::{CASTING_BASIN, CASTING_TABLE, POUR_KEY};
use ex::smeltery::casting::{self, Cast};
use mod_api::*;
use rekkit_hooks::{Game, Stack, game, machine};
use serde::{Deserialize, Serialize};

const CAST: u32 = 0;
const RESULT: u32 = 1;
const DEFAULT_CAPACITY: u32 = 144;
const GEAR_TAG: &str = "#c:gears";

fn gear_tagged(game: &Game, item: &str) -> bool {
    let Some(key) = game.key(item) else {
        return false;
    };
    let tags = game.host.tags();
    let Some(tag) = Identifier::parse("c:gears")
        .ok()
        .and_then(|id| tags.key(&id))
    else {
        return false;
    };
    tags.is_in_tag(key, tag) == Some(true)
}

#[derive(Default, Serialize, Deserialize)]
struct Pour {
    fluid: Option<String>,
    amount: u32,
    delay: u32,
}

pub fn register(r: &mut dyn Registrar) {
    let tables: [(&str, &'static [Cast]); 2] = [
        (CASTING_TABLE, casting::TABLE),
        (CASTING_BASIN, casting::BASIN),
    ];
    for (block, table) in tables {
        let name = block.trim_start_matches("tconstruct:");
        let key = r.block_key(block);
        let part_key = r.block_key(block);
        r.block_part(part_key, CastingUse);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, CastingBlock(table)) {
            log::error!("{block}: {error:?}");
        }
        r.block_entity_capability_before_game(&FLUIDS, &entity, move |_, at| {
            Some(Box::new(Caster { side: at, table }))
        });
        r.block_container(
            &key,
            ModContainer {
                slots: 2,
                menu: None,
                inputs: Vec::new(),
                outputs: vec![RESULT as usize],
                faces: std::array::from_fn(|_| vec![RESULT as usize]),
            },
        );
    }
}

fn read(host: &mut dyn ServerHost, side: &BlockSide) -> Pour {
    let mut game = Game::at(host, side.level);
    game.native_with_mod_block_entity(side.pos, |other| machine::get::<Pour>(&other.nbt, POUR_KEY))
        .flatten()
        .unwrap_or_default()
}

struct Caster {
    side: BlockSide,
    table: &'static [Cast],
}

impl ResourceHandler<FluidResource> for Caster {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let fluid = read(host, &self.side).fluid?;
        let key = host.fluid_key(&fluid)?;
        Some(FluidResource::of(&FluidStack::new(key, 1)))
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        read(host, &self.side).amount
    }

    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        DEFAULT_CAPACITY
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
        let cast = game
            .item_slot(self.side.pos, CAST)
            .map(|raw| game.stack(&raw).item);
        if game.item_slot(self.side.pos, RESULT).is_some() {
            return 0;
        }
        let lookup = match cast.as_deref() {
            Some(item) if gear_tagged(&game, item) => Some(GEAR_TAG),
            other => other,
        };
        let limit = casting::find(self.table, &name, lookup)
            .map_or(DEFAULT_CAPACITY, |recipe| recipe.amount);
        let mut took = 0;
        game.native_with_mod_block_entity(self.side.pos, |other| {
            let mut pour: Pour = machine::get(&other.nbt, POUR_KEY).unwrap_or_default();
            if pour.fluid.as_deref().is_some_and(|held| held != name) {
                return;
            }
            took = amount.min(limit.saturating_sub(pour.amount));
            if took == 0 {
                return;
            }
            pour.fluid = Some(name.clone());
            pour.amount += took;
            machine::put(&mut other.nbt, POUR_KEY, &pour);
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

fn cooling(game: &mut Game, pos: [i32; 3]) -> bool {
    game.native_with_mod_block_entity(pos, |other| {
        machine::get::<Pour>(&other.nbt, POUR_KEY).is_some_and(|pour| pour.delay > 0)
    })
    .unwrap_or(false)
}

struct CastingUse;

#[mod_api::horizon_part]
impl BlockPart for CastingUse {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.item_slot(pos, CAST).is_some() || cooling(&mut game, pos) {
            return None;
        }
        let mut one = game.stack(held);
        one.count = 1;
        let item = game.engine(&one)?;
        if !game.set_item_slot(pos, CAST, Some(item)) {
            return None;
        }
        if !game.consume_held() {
            let _ = game.set_item_slot(pos, CAST, None);
            return None;
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if cooling(&mut game, pos) {
            return None;
        }
        let slot = if game.item_slot(pos, RESULT).is_some() {
            RESULT
        } else if game.item_slot(pos, CAST).is_some() {
            CAST
        } else {
            return None;
        };
        let raw = game.item_slot(pos, slot)?;
        let stack = game.stack(&raw);
        if !game.set_item_slot(pos, slot, None) {
            return None;
        }
        game.set_held(&stack);
        Some(InteractionResult::Success)
    }
}

struct CastingBlock(&'static [Cast]);

#[mod_api::horizon_part]
impl BlockPart for CastingBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for CastingBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        machine::sized(&mut event.entity.items, RESULT as usize + 1);
        let mut pour: Pour = machine::get(&event.entity.nbt, POUR_KEY).unwrap_or_default();
        let cast = event
            .entity
            .items
            .get(CAST as usize)
            .and_then(Option::as_ref)
            .map(|raw| game.stack(raw).item);
        let Some(fluid) = pour.fluid.clone() else {
            return;
        };
        let Some(recipe) = casting::find(self.0, &fluid, cast.as_deref()) else {
            return;
        };
        if pour.amount < recipe.amount {
            return;
        }
        if pour.delay == 0 {
            pour.delay = recipe.cooling.max(1);
        } else {
            pour.delay -= 1;
            let result_free = event
                .entity
                .items
                .get(RESULT as usize)
                .is_some_and(Option::is_none);
            if pour.delay == 0 && result_free {
                let stack = Stack {
                    item: recipe.result.into(),
                    count: 1,
                    damage: 0,
                    extra: None,
                };
                if let Some(key) = game.key(recipe.result)
                    && let Some(item) = game::build(key, &stack)
                {
                    event.entity.items[RESULT as usize] = Some(item);
                    if !recipe.kept {
                        event.entity.items[CAST as usize] = None;
                    }
                    if recipe.result.ends_with("_cast") {
                        event.entity.items.swap(CAST as usize, RESULT as usize);
                    }
                    pour = Pour::default();
                }
            }
        }
        machine::put(&mut event.entity.nbt, POUR_KEY, &pour);
    }
}
