//! The escritoire on the engine: its block, slots and screen.

use super::bees::{Nest, bee_item, bee_of, slot};
use super::machines::{PipeRules, pipe_items};
use super::{engine_stack, facing_toward, held as held_of};
use fo::bees::escritoire::{
    Game as Research, INPUTS, RESULTS, Reward, SLOTS, SPECIMEN, State, Status, accepts, stow,
};
use fo::bees::housing::Hatchery;
use fo::bees::{Bee, Caste, Mutation, SPECIES};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, component_text, game, machine};

const ID: &str = "forestry:escritoire";
const SHEET: &str = "forestry:gui/escritoire";
const PROBE: [f32; 4] = [14.0, 16.0, 22.0, 25.0];
const TOKEN: f32 = 22.0;
const TOKENS: [[f32; 2]; 22] = [
    [115.0, 51.0],
    [115.0, 77.0],
    [94.0, 90.0],
    [73.0, 77.0],
    [73.0, 51.0],
    [94.0, 38.0],
    [115.0, 25.0],
    [136.0, 38.0],
    [136.0, 64.0],
    [136.0, 90.0],
    [115.0, 103.0],
    [94.0, 116.0],
    [73.0, 103.0],
    [52.0, 90.0],
    [52.0, 64.0],
    [52.0, 38.0],
    [73.0, 25.0],
    [94.0, 12.0],
    [52.0, 12.0],
    [136.0, 12.0],
    [52.0, 116.0],
    [136.0, 116.0],
];
/// `gui.escritoire.instructions`, broken to the original's half-size column.
const INSTRUCTIONS: [&str; 7] = [
    "Place a genetic",
    "sample in the",
    "center to begin.",
    "Place more in the",
    "left slots and",
    "examine them for",
    "help.",
];

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("escritoire")
        .blocks(&["escritoire"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, EscritoireBlock) {
        log::error!("{ID}: {error:?}");
    }
    let block = r.block_key(ID);
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(ID.into()),
            inputs: std::iter::once(SPECIMEN).chain(INPUTS).collect(),
            outputs: RESULTS.collect(),
            faces: std::array::from_fn(|_| (0..SLOTS).collect()),
        },
    );
    r.block_entity_capability_before_game(&ITEMS, &entity, |host, at| pipe_items(Doors, host, at));
    r.menu_part(ID, Slots);
}

fn rng(game: &Game, pos: [i32; 3], salt: i32) -> XorShift64 {
    let [x, y, z] = pos.map(|v| u64::from(v as u32));
    let time = game.game_time().unsigned_abs();
    super::rolls(time ^ x << 40 ^ y << 20 ^ z ^ (salt as u64) << 52)
}

fn species_at(uid: &str) -> i32 {
    SPECIES.iter().position(|s| s.uid == uid).unwrap_or(0) as i32
}

/// The open screen's numbers: status, bounty, then a token each (its species only while shown).
fn data(state: &Research) -> Vec<i32> {
    let mut data = vec![state.status as i32, state.bounty as i32];
    data.extend(state.tokens.iter().map(|token| {
        let shown = match token.state {
            State::Unrevealed => 0,
            _ => species_at(&token.species) + 1,
        };
        token.state as i32 | shown << 3
    }));
    data
}

fn specimen(game: &Game, entity: &Entity) -> Option<Held> {
    let stack = entity.items.get(SPECIMEN)?.as_ref()?;
    Some(slot(game, stack))
}

fn key(held: &Held) -> &str {
    held.extra.as_deref().unwrap_or(&held.item_id)
}

fn follow(state: &mut Research, held: Option<&Held>, rng: &mut XorShift64) {
    let bee = || held.and_then(bee_of).map(|(_, bee)| bee);
    state.follow(held.map(key), bee, rng);
}

/// A research note's item, its NBT as the original writes it (`ResearchNote.writeToNBT`).
fn note(mutation: &Mutation) -> Held {
    let text = |value: &str| Tag::String(value.into());
    let mut inner = Compound::default();
    inner.insert("ROT".into(), text("rootBees"));
    inner.insert("AL0".into(), text(mutation.parents[0]));
    inner.insert("AL1".into(), text(mutation.parents[1]));
    inner.insert("RST".into(), text(mutation.result));
    let mut data = Compound::default();
    data.insert("TYP".into(), Tag::Byte(1));
    data.insert("INN".into(), Tag::Compound(inner));
    let mut all = Compound::default();
    all.insert("minecraft:custom_data".into(), Tag::Compound(data));
    let mut held = Held::new("forestry:research_note", 1);
    held.extra = component_text::write(&all);
    held
}

/// Runs `change` on the slots' stacks and writes back the ones it altered.
fn with_slots(game: &Game, entity: &mut Entity, change: impl FnOnce(&mut [Option<Held>])) {
    let mut slots: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| slot(game, item)))
        .collect();
    slots.resize(SLOTS, None);
    let before = slots.clone();
    change(&mut slots);
    for (at, (was, now)) in before.iter().zip(&slots).enumerate() {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|now| {
            let made = engine_stack(game, now);
            if made.is_none() {
                log::error!("there is no item {}", now.item_id);
            }
            made
        });
        if let Some(item) = entity.items.get_mut(at) {
            *item = made;
        }
    }
}

/// Button 0 probes, button n turns over token n - 1.
fn press(game: &Game, pos: [i32; 3], entity: &mut Entity, button: i32) {
    let mut state: Research = machine::load(&entity.nbt).unwrap_or_default();
    let mut rng = rng(game, pos, button);
    let held = specimen(game, entity);
    follow(&mut state, held.as_ref(), &mut rng);
    let Some((_, bee)) = held.as_ref().and_then(bee_of) else {
        return;
    };
    if button == 0 {
        with_slots(game, entity, |slots| {
            state.probe(&bee, &mut slots[INPUTS], &mut rng)
        });
    } else if let Ok(at) = usize::try_from(button - 1)
        && state.choose(at)
    {
        let rewards = state.rewards(&bee, &mut rng);
        with_slots(game, entity, |slots| {
            for reward in rewards {
                let stack = match reward {
                    Reward::Note(mutation) => note(mutation),
                    Reward::Items(item, count) => {
                        let mut stack = Nest.product(item);
                        stack.count = count.min(stack.max_stack_size);
                        stack
                    }
                };
                stow(&mut slots[RESULTS], stack);
            }
        });
    }
    entity.data = data(&state);
    machine::store(&mut entity.nbt, &state);
}

fn inside([x, y]: [f32; 2], [left, top, w, h]: [f32; 4]) -> bool {
    x >= left && x < left + w && y >= top && y < top + h
}

/// The token under the pointer, of those on the board.
fn token_at(at: [f32; 2], data: &[i32]) -> Option<usize> {
    let count = data.len().saturating_sub(2);
    let mut places = TOKENS.iter().take(count);
    places.position(|&[x, y]| inside(at, [x, y, TOKEN, TOKEN]))
}

fn shown(token: i32) -> Option<&'static str> {
    let at = usize::try_from((token >> 3) - 1).ok()?;
    SPECIES.get(at).map(|species| species.uid)
}

/// An item to draw: the drone of a species, or one of the two plain icons.
fn icon(host: &dyn ClientHost, held: &Held) -> Option<ItemStack> {
    let key = Identifier::parse(&held.item_id).ok();
    let key = key.and_then(|id| host.item_key(&id))?;
    let stack = Stack {
        item: held.item_id.clone(),
        count: held.count,
        damage: 0,
        extra: held.extra.clone(),
    };
    game::build(key, &stack)
}

struct EscritoireBlock;

#[mod_api::horizon_part]
impl BlockPart for EscritoireBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let states = level.block_states();
        Some(Some(event.state.with(&states, "facing", facing).ok()?))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EscritoireBlock {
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
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let mut state: Research = machine::load(&entity.nbt).unwrap_or_default();
        let held = specimen(&game, &entity);
        follow(&mut state, held.as_ref(), &mut rng(&game, event.pos, 0));
        entity.data = data(&state);
        machine::store(&mut entity.nbt, &state);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let places = [
            [97.0, 67.0],
            [177.0, 85.0],
            [195.0, 85.0],
            [177.0, 103.0],
            [195.0, 103.0],
            [177.0, 121.0],
            [195.0, 121.0],
            [17.0, 49.0],
            [17.0, 67.0],
            [17.0, 85.0],
            [17.0, 103.0],
            [17.0, 121.0],
        ];
        Some(Screen {
            width: 228.0,
            height: 235.0,
            slots: places.into_iter().map(Some).collect(),
            inventory_x: 34.0,
            inventory_y: 153.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if event.data.first() != Some(&(Status::Playing as i32)) {
            return None;
        }
        if inside(event.at, PROBE) {
            return Some(0);
        }
        token_at(event.at, event.data).map(|at| at as i32 + 1)
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if inside(event.at, PROBE) {
            event.lines.push("Examine Specimens".into());
        } else if let Some(at) = token_at(event.at, event.data)
            && let Some(uid) = event.data.get(at + 2).copied().and_then(shown)
        {
            let name = Bee::of(uid).species().name;
            event.lines.push(format!("{name} Drone").as_str().into());
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        press(&game, event.context.pos, &mut entity, event.context.id);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let number = |at: usize| event.data.get(at).copied().unwrap_or(0);
        let (status, bounty) = (number(0), number(1));
        let tokens = event.data.get(2..).unwrap_or_default();
        let paper = Held::new("minecraft:paper", 1);
        let book = Held::new("minecraft:book", 1);
        let mut items = Vec::new();
        let mut marks = Vec::new();
        let mut page = Page::new(event.draw, origin, SHEET, [228.0, 235.0]);
        page.part([PROBE[0], PROBE[1]], [228.0, 22.0], [PROBE[2], PROBE[3]]);
        for (&token, &[x, y]) in tokens.iter().zip(&TOKENS) {
            let state = token & 7;
            let species = shown(token);
            let mut tint = 0xFF_FFFF;
            let held = match species {
                Some(uid) => {
                    tint = Bee::of(uid).species().colours[0];
                    if state == State::Matched as i32 {
                        let channel = |at: u32| ((tint >> at & 0xFF) * 7 / 10) << at;
                        tint = channel(16) | channel(8) | channel(0);
                    }
                    bee_item(Caste::Drone, &Bee::of(uid))
                }
                None => book.clone(),
            };
            page.sprite(SHEET, [228.0, 0.0, TOKEN, TOKEN], [x, y], Some(tint));
            items.push((held, [x + 3.0, y + 3.0]));
            // shortcut: letters for the marks, use `errors/unknown` and `errors/errored` once extracted.
            if state == State::Selected as i32 {
                marks.push(("?", [x + 2.0, y + 2.0]));
            } else if state == State::Failed as i32 {
                marks.push(("X", [x + 2.0, y + 2.0]));
            }
        }
        for at in 0..=bounty / 4 {
            items.push((paper.clone(), [170.0 + at as f32 * 8.0, 7.0]));
        }
        for (held, [x, y]) in items {
            if let Some(stack) = icon(host, &held) {
                event
                    .draw
                    .item_stack(&stack, [origin[0] + x, origin[1] + y], 16.0);
            }
        }
        for (mark, [x, y]) in marks {
            event
                .draw
                .text(mark, [origin[0] + x, origin[1] + y], 0xFFFF_0000, true);
        }
        let mut line = |text: &str, y: f32| {
            let at = [origin[0] + 170.0, origin[1] + y];
            event
                .draw
                .text_scaled(text, at, 0xFF00_0000 | LABEL, false, 0.5);
        };
        line(&format!("Attempt No. {}", 16 - bounty.min(16)), 26.0);
        if status == Status::Empty as i32 {
            for (at, text) in INSTRUCTIONS.iter().enumerate() {
                line(text, 36.0 + at as f32 * 5.0);
            }
        }
    }
}

/// What a player may put in each slot.
struct Slots;

/// The bee in a container's specimen slot.
fn bee_in(host: &dyn Host, stack: &ItemStack) -> Option<Bee> {
    let mut held = Held::new(stack.item().id(host).to_string(), stack.count());
    held.extra = stack
        .components()
        .and_then(|c| component_text::write(c.as_nbt()));
    bee_of(&held).map(|(_, bee)| bee)
}

#[mod_api::horizon_part]
impl MenuPart for Slots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let specimen = event.context.slot(MenuContainer::Main, SPECIMEN);
        let bee = specimen.and_then(|stack| bee_in(host, stack));
        let id = event.stack.item().id(host).to_string();
        event.may_place &= accepts(bee.as_ref(), event.slot, &id);
        if event.slot == SPECIMEN {
            event.max_stack = 1;
        }
    }
}

/// What a pipe may do: the results come out, and samples follow the specimen.
struct Doors;

impl PipeRules for Doors {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        let game = Game::at(host, at.level);
        let specimen = game.item_slot(at.pos, SPECIMEN as u32);
        if slot == SPECIMEN && specimen.is_some() {
            return false;
        }
        let bee = specimen.and_then(|stack| bee_of(&held_of(&game, &stack)).map(|(_, bee)| bee));
        accepts(bee.as_ref(), slot, &game.item_id(item))
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, slot: usize, _: ItemKey) -> bool {
        RESULTS.contains(&slot)
    }
}
