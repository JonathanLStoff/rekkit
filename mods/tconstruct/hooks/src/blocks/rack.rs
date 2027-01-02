use ex::smeltery::drying::RECIPES;
use mod_api::*;
use rekkit_hooks::{Game, Stack, game, machine};
use serde::{Deserialize, Serialize};

const BLOCK: &str = "tconstruct:dryer_rack";
const NAME: &str = "dryer_rack";
const SLOT: u32 = 0;
const RACK: &str = "rack";
const KEY: &str = "dry";

#[derive(Default, Serialize, Deserialize)]
struct Dry {
    shown: Option<String>,
    progress: u32,
}

fn placed(face: Direction, yaw: f32) -> &'static str {
    match face {
        Direction::Up | Direction::Down => {
            let along_z = (yaw / 90.0 + 0.5).floor() as i32 & 1 == 1;
            match (matches!(face, Direction::Up), along_z) {
                (true, true) => "floor_z",
                (true, false) => "floor_x",
                (false, true) => "ceiling_z",
                (false, false) => "ceiling_x",
            }
        }
        Direction::North => "wall_south",
        Direction::South => "wall_north",
        Direction::East => "wall_west",
        Direction::West => "wall_east",
    }
}

fn sent(entity: &ModBlockEntity) -> Option<Compound> {
    let key = KEY.into();
    let value = entity.nbt.get(&key)?.clone();
    let mut nbt = Compound::default();
    nbt.insert(key, value);
    Some(nbt)
}

struct Rack;

#[mod_api::horizon_part]
impl BlockPart for Rack {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let rack = placed(event.context.face, event.context.yaw);
        Some(Some(event.state.with(&states, RACK, rack).ok()?))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.item_slot(pos, SLOT).is_some() {
            return None;
        }
        let mut one = game.stack(held);
        one.count = 1;
        if !RECIPES.iter().any(|recipe| recipe.input == one.item) {
            return None;
        }
        let item = game.engine(&one)?;
        if !game.set_item_slot(pos, SLOT, Some(item)) {
            return None;
        }
        if !game.consume_held() {
            let _ = game.set_item_slot(pos, SLOT, None);
            return None;
        }
        let shown = Some(one.item.clone());
        game.native_with_mod_block_entity(pos, |other| {
            machine::put(&mut other.nbt, KEY, &Dry { shown, progress: 0 });
        });
        game.sync(pos);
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
        let raw = game.item_slot(pos, SLOT)?;
        let stack = game.stack(&raw);
        game.set_held(&stack);
        let _ = game.set_item_slot(pos, SLOT, None);
        game.native_with_mod_block_entity(pos, |other| {
            machine::put(&mut other.nbt, KEY, &Dry::default());
        });
        game.sync(pos);
        Some(InteractionResult::Success)
    }
}

struct RackEntity;

#[mod_api::horizon_part]
impl BlockPart for RackEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for RackEntity {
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
        let Some(raw) = event.entity.items.get(SLOT as usize).cloned().flatten() else {
            return;
        };
        let input = game.stack(&raw).item;
        let Some(recipe) = RECIPES.iter().find(|recipe| recipe.input == input) else {
            return;
        };
        let mut dry: Dry = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        dry.progress += 1;
        if dry.progress >= recipe.time {
            let result = Stack {
                item: recipe.result.into(),
                count: 1,
                damage: 0,
                extra: None,
            };
            let built = game
                .key(recipe.result)
                .and_then(|key| game::build(key, &result));
            if let Some(item) = built
                && let Some(slot) = event.entity.items.get_mut(SLOT as usize)
            {
                *slot = Some(item);
                dry.progress = 0;
                dry.shown = Some(recipe.result.into());
            }
        }
        machine::put(&mut event.entity.nbt, KEY, &dry);
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        sent(event.entity)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let dry: Dry = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        let Some(shown) = dry.shown else {
            return;
        };
        let Ok(id) = Identifier::parse(&shown) else {
            return;
        };
        let Some(key) = host.item_key(&id) else {
            return;
        };
        let stack = Stack {
            item: shown,
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(item) = game::build(key, &stack) else {
            return;
        };
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([0.5, 0.3, 0.5]);
        draw.scale([0.5, 0.5, 0.5]);
        draw.item(&item, ItemDisplayContext::Gui, None, 0);
        draw.pop();
    }
}

pub fn register(r: &mut dyn Registrar) {
    let part_key = r.block_key(BLOCK);
    r.block_part(part_key, Rack);
    let key = r.block_key(BLOCK);
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, RackEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    r.block_container(
        &key,
        ModContainer {
            slots: 1,
            menu: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| Vec::new()),
        },
    );
}
