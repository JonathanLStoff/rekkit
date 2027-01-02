use super::{ALEMBIC, load_alembic, save_alembic, seed};
use crate::tags;
use mod_api::*;
use rekkit_hooks::Entity;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use rekkit_hooks::page::Page;
use serde::{Deserialize, Serialize};
use tc::aspect::AspectList;
use tc::essentia::Alembic;
use tc::furnace::{FURNACE_CAP, Furnace, feed_column};

pub const BLOCK: &str = "thaumrust_4:alchemical_furnace";
const KEY: &str = "Furnace";
const INPUT: usize = 0;
const FUEL: usize = 1;
const LAVA: &str = "minecraft:lava_bucket";
const BUCKET: &str = "minecraft:bucket";
const TEXTURE: &str = "thaumrust_4:gui/alchemical_furnace";
const SIZE: [f32; 2] = [176.0, 166.0];
const ALEMBIC_STACK: i32 = 5;

fn burn_time(host: &dyn Host, item: ItemKey) -> i32 {
    host.item_burn_time(item).unwrap_or(0)
}

const BELLOWS: &str = "thaumrust_4:arcane_bellows";

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    aspects: Vec<(String, i32)>,
    burn: i32,
    burn_max: i32,
    cook: i32,
    speed_boost: bool,
}

fn load(nbt: &Compound) -> Furnace {
    let saved: Saved = machine::get(nbt, KEY).unwrap_or_default();
    let mut aspects = AspectList::new();
    for (tag, amount) in &saved.aspects {
        aspects.add(tag, *amount);
    }
    Furnace {
        aspects,
        burn: saved.burn,
        burn_max: saved.burn_max,
        cook: saved.cook,
        speed_boost: saved.speed_boost,
    }
}

fn save(nbt: &mut Compound, furnace: &Furnace) {
    let saved = Saved {
        aspects: furnace
            .aspects
            .iter()
            .map(|(tag, amount)| (tag.to_owned(), amount))
            .collect(),
        burn: furnace.burn,
        burn_max: furnace.burn_max,
        cook: furnace.cook,
        speed_boost: furnace.speed_boost,
    };
    machine::put(nbt, KEY, &saved);
}

fn tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut Entity) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let time = game.game_time();
    let mut furnace = load(&entity.nbt);
    let input = entity.items[INPUT]
        .as_ref()
        .map(|s| tags::of(&game.stack(s)))
        .filter(|t| !t.is_empty());
    if let (true, Some(fuel)) = (
        furnace.needs_fuel(input.as_ref()),
        entity.items[FUEL].as_ref().map(|s| game.stack(s)),
    ) {
        let time_burn = game
            .key(&fuel.item)
            .map_or(0, |key| burn_time(&*game.host, key));
        if time_burn > 0 {
            furnace.fuel(time_burn, false);
            let spent = (fuel.item == LAVA)
                .then(|| {
                    game.engine(&Stack {
                        item: BUCKET.into(),
                        count: 1,
                        damage: 0,
                        extra: None,
                    })
                })
                .flatten();
            entity.items[FUEL] = entity.items[FUEL]
                .take()
                .and_then(|s| s.shrink(1))
                .or(spent);
        }
    }
    let bellows = [[1, 0], [-1, 0], [0, 1], [0, -1]]
        .iter()
        .filter(|d| game.native_block([pos[0] + d[0], pos[1], pos[2] + d[1]]) == BELLOWS)
        .count() as i32;
    if furnace.step(input.as_ref(), bellows).is_some() {
        entity.items[INPUT] = entity.items[INPUT].take().and_then(|s| s.shrink(1));
    }
    let mut cells = Vec::new();
    let mut alembics: Vec<Alembic> = Vec::new();
    for dy in 1..=ALEMBIC_STACK {
        let at = [pos[0], pos[1] + dy, pos[2]];
        if game.native_block(at) != ALEMBIC {
            break;
        }
        let Some(alembic) = game.native_with_mod_block_entity(at, |other| load_alembic(&other.nbt))
        else {
            break;
        };
        cells.push(at);
        alembics.push(alembic);
    }
    let mut dice = seed(pos, time);
    feed_column(&mut furnace, &mut alembics, &mut dice);
    for (at, alembic) in cells.into_iter().zip(alembics.iter()) {
        game.native_with_mod_block_entity(at, |other| save_alembic(&mut other.nbt, alembic));
    }
    game.native_set_block_property(pos, "lit", if furnace.burn > 0 { "true" } else { "false" });
    let flame = if furnace.burn_max > 0 {
        furnace.burn * 20 / furnace.burn_max
    } else {
        0
    };
    let cook = input.as_ref().map_or(0, |t| {
        furnace.cook * 46 / Furnace::smelt_time(t.visible_size(), 0).max(1)
    });
    let vis = furnace.vis() * 48 / FURNACE_CAP;
    entity.data = vec![flame, cook, vis];
    save(&mut entity.nbt, &furnace);
}

fn container() -> ModContainer {
    ModContainer {
        slots: 2,
        menu: Some(BLOCK.into()),
        inputs: vec![INPUT, FUEL],
        outputs: vec![INPUT, FUEL],
        faces: std::array::from_fn(|face| match face {
            0 => vec![FUEL],
            1 => Vec::new(),
            _ => vec![INPUT],
        }),
    }
}

fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [[80.0, 8.0], [80.0, 48.0]].into_iter().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn parts(data: &[i32]) -> Vec<([f32; 2], [f32; 2], [f32; 2])> {
    let at = |i: usize| data.get(i).copied().unwrap_or(0).max(0) as f32;
    let (flame, cook, vis) = (at(0), at(1), at(2));
    vec![
        ([60.0, 8.0], [232.0, 0.0], [10.0, 55.0]),
        (
            [80.0, 26.0 + 20.0 - flame],
            [176.0, 20.0 - flame],
            [16.0, flame],
        ),
        (
            [106.0, 13.0 + 46.0 - cook],
            [216.0, 46.0 - cook],
            [9.0, cook],
        ),
        ([61.0, 12.0 + 48.0 - vis], [200.0, 48.0 - vis], [8.0, vis]),
    ]
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= match event.slot {
            FUEL => burn_time(host, event.stack.item()) > 0,
            _ => true,
        };
    }
}

struct Furnace_;

#[mod_api::horizon_part]
impl BlockEntityPart for Furnace_ {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(host, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        page.part([0.0, 0.0], [0.0, 0.0], SIZE);
        for (at, from, size) in parts(event.data) {
            page.part(at, from, size);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Furnace_ {}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(BLOCK, SlotRules);
    let entity = r
        .block_entity_type("alchemical_furnace")
        .blocks(&["alchemical_furnace"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Furnace_) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}
