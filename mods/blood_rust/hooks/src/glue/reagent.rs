use blood_rust::reagent::{
    self, BELLJAR_CAPACITY, CONDUIT_TANK_CAPACITY, Conduit, Reagent, ReagentTank, Routes,
    Segmented, TRANSFER_PER_TICK,
};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge, machine};

use super::{altar, network, registry, relay_render, sigil};

const CALCINATOR: &str = "blood_rust:alchemic_calcinator";
const BELLJAR: &str = "blood_rust:crystal_belljar";
const RELAY: &str = "blood_rust:alchemy_relay";
const SEGMENTER: &str = "blood_rust:alchemic_segmenter";

const CRYSTAL: &str = "blood_rust:alchemic_router";
const CLEARER: &str = "blood_rust:alchemic_cleanser";

const CALCINATOR_TANK: u32 = 4000;
const CALCINATOR_BUFFER: u32 = 2000;

const LP_PER_TICK: i32 = 10;
const TICKS_PER_REAGENT: i32 = 200;

const COMPARATOR: &str = "Comparator";

const TANKS: &str = "reagentTanks";

const MAX_DISTANCE: i32 = 6;

pub(crate) const TINT: &str = "blood_rust:reagent";

const GREY: u32 = 0xFFAA_AAAA;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Relay,
    Calcinator,
    Belljar,
}

impl Kind {
    fn of(block: &str) -> Option<Kind> {
        match block {
            RELAY => Some(Kind::Relay),
            CALCINATOR => Some(Kind::Calcinator),
            BELLJAR => Some(Kind::Belljar),
            _ => None,
        }
    }

    fn max_routes(self) -> usize {
        match self {
            Kind::Relay => 5,
            _ => 1,
        }
    }

    fn stops_on_redstone(self) -> bool {
        self != Kind::Belljar
    }

    fn shown(self, tanks: &Segmented) -> i32 {
        if self != Kind::Relay && tanks.opacity() == 0 {
            relay_render::HIDDEN
        } else {
            tanks.colour() as i32
        }
    }

    fn fresh(self) -> Conduit {
        match self {
            Kind::Relay => Conduit {
                tanks: Segmented::new(2, CONDUIT_TANK_CAPACITY),
                ..Conduit::default()
            },
            Kind::Calcinator => Conduit {
                tanks: Segmented::new(1, CALCINATOR_TANK),
                buffer: Some(ReagentTank::new(CALCINATOR_BUFFER)),
                ..Conduit::default()
            },
            Kind::Belljar => Conduit {
                tanks: Segmented::new(1, BELLJAR_CAPACITY),
                ..Conduit::default()
            },
        }
    }
}

fn load(nbt: &Compound, kind: Kind) -> Conduit {
    machine::load::<Conduit>(nbt).unwrap_or_else(|| kind.fresh())
}

fn custom(stack: &ItemStack, key: &str) -> Option<String> {
    bridge::custom_data(stack).remove(key)
}

fn put_custom(stack: &mut ItemStack, key: &str, value: &str) {
    let mut data = bridge::custom_data(stack);
    data.insert(key.to_string(), value.to_string());
    bridge::set_custom_data(stack, &data, None);
}

fn reagent_of(stack: &ItemStack) -> Option<Reagent> {
    custom(stack, "reagent").and_then(|id| Reagent::from_id(&id))
}

fn held_at(game: &mut Game<'_>, pos: [i32; 3]) -> Vec<Reagent> {
    let Some(kind) = Kind::of(&game.native_block(pos)) else {
        return Vec::new();
    };
    game.native_with_mod_block_entity(pos, |other| load(&other.nbt, kind).tanks.held())
        .unwrap_or_default()
}

pub(super) fn amounts(game: &mut Game<'_>, pos: [i32; 3]) -> Vec<(Reagent, u32)> {
    let Some(kind) = Kind::of(&game.native_block(pos)) else {
        return Vec::new();
    };
    game.native_with_mod_block_entity(pos, |other| {
        let tanks = load(&other.nbt, kind).tanks.tanks;
        tanks
            .iter()
            .filter_map(|tank| Some((tank.reagent()?, tank.amount())))
            .collect()
    })
    .unwrap_or_default()
}

pub(super) fn change(game: &mut Game<'_>, pos: [i32; 3], id: &str, amount: i32) -> bool {
    let (Some(kind), Some(reagent)) = (Kind::of(&game.native_block(pos)), Reagent::from_id(id))
    else {
        return false;
    };
    game.native_with_mod_block_entity(pos, |other| {
        let mut state = load(&other.nbt, kind);
        if amount < 0 {
            state.tanks.drain(reagent, amount.unsigned_abs(), false);
        } else {
            state.tanks.fill(reagent, amount.unsigned_abs(), false);
        }
        machine::store(&mut other.nbt, &state);
    })
    .is_some()
}

fn segmenter_next(held: &[Reagent], past: Option<Reagent>) -> Option<Reagent> {
    let first = *held.first()?;
    let Some(i) = past.and_then(|p| held.iter().position(|r| *r == p)) else {
        return Some(first);
    };
    if i + 1 == held.len() {
        Some(first)
    } else {
        None
    }
}

fn crystal_next(held: &[Reagent], past: Option<Reagent>) -> Option<Reagent> {
    let at = past.and_then(|p| held.iter().position(|r| *r == p));
    match at {
        Some(i) if i + 1 < held.len() => held.get(i + 1).copied(),
        _ => held.first().copied(),
    }
}

fn name_with_reagent(item: &str, stack: &ItemStack) -> Option<Text> {
    let reagent = reagent_of(stack)?;
    let own = Text::translate(format!("item.blood_rust.{item}"), Vec::new());
    Some(own.append(Text::literal(format!(" ({})", reagent.id()))))
}

fn jar_lines(stack: &ItemStack) -> Vec<String> {
    if custom(stack, TANKS).is_none() {
        return vec!["- Empty".into()];
    }
    let contents = match jar_contents(stack) {
        Some((reagent, amount)) => {
            format!(
                "- {}: {amount}/{}k AR",
                reagent.id(),
                BELLJAR_CAPACITY / 1000
            )
        }
        None => "- Empty".into(),
    };
    vec!["Current Contents:".into(), contents]
}

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host);
    if &*id == BELLJAR {
        let lines = jar_lines(event.stack).into_iter();
        event
            .lines
            .extend(lines.map(|line| (Text::literal(line), GREY)));
        return;
    }
    let about = match &*id {
        CRYSTAL => ["A tool to tune alchemy", "reagent transmission"],
        SEGMENTER => [
            "Used to designate which",
            "reagents can go into a container",
        ],
        CLEARER => [
            "Used to clear the destination",
            "list for an alchemy container",
        ],
        _ => return,
    };
    let mut lines: Vec<String> = about.map(String::from).to_vec();
    if &*id != CLEARER
        && let Some(reagent) = reagent_of(event.stack)
    {
        lines.push(format!("Currently selected reagent: {}", reagent.id()));
    }
    if &*id == CRYSTAL
        && custom(event.stack, "linked").as_deref() == Some("true")
        && let Some([x, y, z]) = saved_pos(event.stack)
    {
        let dimension = custom(event.stack, "dimension").unwrap_or_default();
        lines.push(String::new());
        lines.push(format!("Coords: {x}, {y}, {z}"));
        lines.push(format!("Bound Dimension: {dimension}"));
    }
    let lines = lines.into_iter().map(|line| (Text::literal(line), GREY));
    event.lines.extend(lines);
}

const CREATIVE_TAB: &str = "blood_rust:blood_magic";

const HOLDS_REAGENT: &str = "blood_rust:holds_reagent";

fn jar_contents(stack: &ItemStack) -> Option<(Reagent, u32)> {
    let mut state = Kind::Belljar.fresh();
    fill_from_text(&mut state.tanks.tanks, &custom(stack, TANKS)?);
    let tank = state.tanks.tanks.first()?;
    Some((tank.reagent()?, tank.amount()))
}

pub(crate) fn creative(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    if event.tab.to_string() != CREATIVE_TAB {
        return;
    }
    let Some(jar) = Identifier::parse(BELLJAR)
        .ok()
        .and_then(|id| host.item_key(&id))
    else {
        return;
    };
    let mut anchor = ItemStack::of(jar);
    for reagent in reagent::ALL {
        let mut stack = ItemStack::of(jar);
        let text = format!("{}:{BELLJAR_CAPACITY}", reagent.id());
        put_custom(&mut stack, TANKS, &text);
        event.edits.push(CreativeTabEdit::InsertAfter {
            anchor,
            stack: stack.clone(),
        });
        anchor = stack;
    }
}

pub(crate) fn model_property(event: &mut ItemModelPropertyEvent<'_>) {
    if event.property == HOLDS_REAGENT {
        event.value = jar_contents(event.stack).is_some();
    }
}

pub(crate) fn tint(event: &mut ItemTintSourceEvent<'_>) {
    if event.source == TINT {
        let [r, g, b] = reagent_of(event.stack)
            .or_else(|| jar_contents(event.stack).map(|(reagent, _)| reagent))
            .map_or([255; 3], Reagent::colour);
        event.color = u32::from_be_bytes([255, r, g, b]);
    }
}

pub(super) fn is_reagent_block(block: &str) -> bool {
    Kind::of(block).is_some()
}

pub(super) fn shows_beams(item: &str) -> bool {
    [CRYSTAL, SEGMENTER, CLEARER, "blood_rust:divination_sigil"].contains(&item)
}

fn saved_pos(stack: &ItemStack) -> Option<[i32; 3]> {
    let data = bridge::custom_data(stack);
    let axis = |key: &str| data.get(key)?.parse::<i32>().ok();
    Some([axis("x")?, axis("y")?, axis("z")?])
}

fn accept(game: &mut Game<'_>, at: [i32; 3], reagent: Reagent, amount: u32, simulate: bool) -> u32 {
    let Some(kind) = Kind::of(&game.native_block(at)) else {
        return 0;
    };
    game.native_with_mod_block_entity(at, |other| {
        let mut state = load(&other.nbt, kind);
        let taken = state.tanks.fill(reagent, amount, simulate);
        if !simulate && taken > 0 {
            machine::store(&mut other.nbt, &state);
        }
        taken
    })
    .unwrap_or(0)
}

fn send(game: &mut Game<'_>, pos: [i32; 3], state: &mut Conduit) {
    let routes: Vec<(Reagent, [i32; 3])> = state.routes.each().collect();
    let mut moved = 0;
    for (reagent, offset) in routes {
        if moved >= TRANSFER_PER_TICK {
            break;
        }
        let offered = state.tanks.drain(reagent, TRANSFER_PER_TICK - moved, true);
        if offered == 0 {
            continue;
        }
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let taken = accept(game, at, reagent, offered, true);
        if taken == 0 {
            continue;
        }
        state.tanks.drain(reagent, taken, false);
        accept(game, at, reagent, taken, false);
        moved += taken;
    }
}

fn move_buffer(state: &mut Conduit) {
    let Some(buffer) = state.buffer.as_mut() else {
        return;
    };
    let Some(reagent) = buffer.reagent() else {
        return;
    };
    let units = buffer.drain(TRANSFER_PER_TICK, true).map_or(0, |(_, n)| n);
    let moved = state.tanks.fill(reagent, units, true);
    if moved == 0 {
        return;
    }
    buffer.drain(moved, false);
    state.tanks.fill(reagent, moved, false);
}

fn calcinate(game: &mut Game<'_>, state: &mut Conduit, items: &mut [Option<ItemStack>]) -> bool {
    let Some(item) = items.get(1).cloned().flatten() else {
        state.progress = 0;
        return false;
    };
    let stack = game.stack(&item);
    let Some((reagent, units)) = reagent::from_item(&stack.item) else {
        return false;
    };
    let Some(buffer) = state.buffer.as_ref() else {
        return false;
    };
    if buffer.clone().fill(reagent, units, true) < units {
        return false;
    }
    let Some(orb) = items.first().cloned().flatten() else {
        return false;
    };
    if registry::tier_of(&game.item_id(orb.item())).is_none() {
        return false;
    }
    let Some(owner) = network::owner_of(&orb).map(|binding| binding.owner) else {
        return false;
    };
    match network::update(|net| net.syphon(owner, LP_PER_TICK)) {
        Some(true) => {}

        Some(false) => {
            sigil::grant(game, owner.0, "minecraft:nausea", 80, 0);
            return false;
        }
        None => return false,
    }
    state.progress += 1;
    if state.progress < TICKS_PER_REAGENT {
        return false;
    }
    state.progress = 0;
    if let Some(buffer) = state.buffer.as_mut() {
        buffer.fill(reagent, units, false);
    }
    let mut left = stack;
    left.count -= 1;
    items[1] = if left.count == 0 {
        None
    } else {
        game.engine(&left)
    };
    true
}

fn calcinator_click(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    player: u128,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, held);
    if game.is_sneaking() {
        return None;
    }
    let Some(held) = held else {
        let slot = if game.item_slot(pos, 1).is_some() {
            1
        } else {
            0
        };
        let Some(stack) = game.item_slot(pos, slot) else {
            return Some(InteractionResult::Success);
        };
        let stack = game.stack(&stack);
        if !game.set_item_slot(pos, slot, None) {
            return None;
        }
        game.give(&stack);
        return Some(InteractionResult::Success);
    };
    let id = game.item_id(held.item());
    if id == SEGMENTER || id == CRYSTAL || id == CLEARER {
        return None;
    }
    let slot = if registry::tier_of(&id).is_some() {
        0
    } else {
        1
    };
    if game.item_slot(pos, slot).is_some() {
        return Some(InteractionResult::Success);
    }
    let mut one = game.stack(held);
    one.count = 1;
    let one = game.engine(&one)?;
    if !game.set_item_slot(pos, slot, Some(one)) {
        return None;
    }
    if !game.consume_held() {
        game.set_item_slot(pos, slot, None);
        return None;
    }
    Some(InteractionResult::Success)
}

struct Calcinator;

#[mod_api::horizon_part]
impl BlockPart for Calcinator {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        calcinator_click(host, event.click.pos, event.click.player, Some(held))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        calcinator_click(host, event.click.pos, event.click.player, None)
    }
}

struct Reagents;

#[mod_api::horizon_part]
impl BlockPart for Reagents {}

#[mod_api::horizon_part]
impl BlockEntityPart for Reagents {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        for key in [relay_render::SHOWN, relay_render::LINKS] {
            if let Some(entry) = event.entity.nbt.get(&key.into()) {
                sent.insert(key.into(), entry.clone());
            }
        }
        Some(sent)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let Some(kind) = Kind::of(&game.native_block(pos)) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let before = event.entity.nbt.clone();
        let mut state = load(&event.entity.nbt, kind);
        let powered = kind.stops_on_redstone() && game.native_neighbor_signal(pos) > 0;
        if !powered {
            send(&mut game, pos, &mut state);
        }
        let mut slots_changed = false;
        if kind == Kind::Calcinator {
            move_buffer(&mut state);
            slots_changed = calcinate(&mut game, &mut state, &mut event.entity.items);
        }
        machine::store(&mut event.entity.nbt, &state);
        let shown = kind.shown(&state.tanks);

        let links = if powered {
            Routes::default()
        } else {
            state.routes.clone()
        };
        if relay_render::shown(&event.entity.nbt) != Some(shown)
            || relay_render::links(&event.entity.nbt) != links
        {
            let entry = Tag::Int(shown);
            event.entity.nbt.insert(relay_render::SHOWN.into(), entry);
            machine::put(&mut event.entity.nbt, relay_render::LINKS, &links);
            game.sync(pos);
        }
        if kind == Kind::Belljar {
            let level = reading(&state);
            if last_reading(&event.entity.nbt) != level {
                event.entity.nbt.insert(COMPARATOR.into(), Tag::Int(level));
                altar::reading_changed(game.level.dimension_id().to_string(), pos);
            }
        }
        *event.reply = if event.entity.nbt == before && !slots_changed {
            BlockEntityTickReply::Unchanged
        } else {
            BlockEntityTickReply::Changed
        };
    }
}

fn reading(state: &Conduit) -> i32 {
    state.tanks.tanks.first().map_or(0, |tank| {
        (15 * tank.amount() / tank.capacity().max(1)) as i32
    })
}

fn last_reading(nbt: &Compound) -> i32 {
    match nbt.get(&COMPARATOR.into()) {
        Some(Tag::Int(level)) => *level,
        _ => 0,
    }
}

fn tanks_text(tanks: &[ReagentTank]) -> String {
    tanks
        .iter()
        .map(|tank| match tank.reagent() {
            Some(reagent) => format!("{}:{}", reagent.id(), tank.amount()),
            None => String::new(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn fill_from_text(tanks: &mut [ReagentTank], text: &str) {
    for (tank, entry) in tanks.iter_mut().zip(text.split(';')) {
        let Some((id, amount)) = entry.split_once(':') else {
            continue;
        };
        if let (Some(reagent), Ok(amount)) = (Reagent::from_id(id), amount.parse::<u32>()) {
            tank.fill(reagent, amount, false);
        }
    }
}

struct Belljar;

#[mod_api::horizon_part]
impl BlockPart for Belljar {
    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        if let Some(nbt) = level.block_entity_data_at([x, y, z]) {
            event.output = last_reading(&nbt);
        }
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(text) = event.stack.and_then(|stack| custom(stack, TANKS)) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |other| {
            let mut state = load(&other.nbt, Kind::Belljar);
            fill_from_text(&mut state.tanks.tanks, &text);
            machine::store(&mut other.nbt, &state);
        });
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let mut game = Game::new(host)?.with_player(event.player, None);
        if !game.is_creative() {
            return None;
        }
        let text = game.native_with_mod_block_entity(event.pos, |other| {
            tanks_text(&load(&other.nbt, Kind::Belljar).tanks.tanks)
        })?;
        let mut jar = game.engine(&Stack {
            item: BELLJAR.into(),
            count: 1,
            damage: 0,
            extra: None,
        })?;
        put_custom(&mut jar, TANKS, &text);
        let jar = game.stack(&jar);
        game.pop_resource(event.pos, jar);
        None
    }
}

pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(BELLJAR) {
        return;
    }
    let Some(entity) = event.block_entity else {
        return;
    };
    let Some(nbt) = level.block_entity_data(entity) else {
        return;
    };
    let text = tanks_text(&load(&nbt, Kind::Belljar).tanks.tanks);
    for drop in event.drops.iter_mut() {
        put_custom(&mut drop.stack, TANKS, &text);
    }
}

struct Segmenter;

#[mod_api::horizon_part]
impl ItemPart for Segmenter {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        *event.name = name_with_reagent("alchemic_segmenter", event.stack);
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != SEGMENTER {
            return None;
        }
        let pos = event.pos;
        let kind = Kind::of(&game.native_block(pos))?;
        let mut stack = event.stack.clone();
        if game.is_sneaking() {
            let held = held_at(&mut game, pos);
            if let Some(next) = segmenter_next(&held, reagent_of(&stack)) {
                put_custom(&mut stack, "reagent", next.id());
                game.native_chat(&format!("Tank Segmenter now set to: {}", next.id()));
            }
        } else if let Some(reagent) = reagent_of(&stack) {
            let tuned = game
                .native_with_mod_block_entity(pos, |other| {
                    let mut state = load(&other.nbt, kind);
                    let count = state.tanks.tanks.len() as u32;
                    let next = state.tanks.tuned_to(reagent) + 1;
                    let next = if next > count { 0 } else { next };
                    state.tanks.set_tuned(reagent, next);
                    machine::store(&mut other.nbt, &state);
                    next
                })
                .unwrap_or(0);
            game.native_chat(&format!(
                "Tank now has {tuned} tank(s) set to: {}",
                reagent.id()
            ));
        } else {
            game.native_with_mod_block_entity(pos, |other| {
                let mut state = load(&other.nbt, kind);
                state.tanks.tuned.clear();
                machine::store(&mut other.nbt, &state);
            });
        }
        let held = game.stack(&stack);
        game.set_held(&held);
        game.answer()
    }
}

struct Crystal;

#[mod_api::horizon_part]
impl ItemPart for Crystal {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        *event.name = name_with_reagent("alchemic_router", event.stack);
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || game.item_id(event.stack.item()) != CRYSTAL || !game.is_sneaking() {
            return None;
        }
        let mut stack = event.stack.clone();
        put_custom(&mut stack, "linked", "false");
        game.native_chat("Clearing saved container...");
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != CRYSTAL {
            return None;
        }
        let pos = event.pos;
        Kind::of(&game.native_block(pos))?;
        let mut stack = event.stack.clone();
        if game.is_sneaking() {
            let held = held_at(&mut game, pos);
            if let Some(next) = crystal_next(&held, reagent_of(&stack)) {
                put_custom(&mut stack, "reagent", next.id());
                game.native_chat(&format!("Attuned Crystal now set to: {}", next.id()));
            }
        } else if custom(&stack, "linked").as_deref() == Some("true") {
            link(&mut game, &stack, pos);
        } else {
            let dimension = game.level.dimension_id().to_string();
            put_custom(&mut stack, "dimension", &dimension);
            for (key, value) in [("x", pos[0]), ("y", pos[1]), ("z", pos[2])] {
                put_custom(&mut stack, key, &value.to_string());
            }
            put_custom(&mut stack, "linked", "true");
            game.native_chat("Linking to selected container.");
        }
        let held = game.stack(&stack);
        game.set_held(&held);
        game.answer()
    }
}

struct Clearer;

#[mod_api::horizon_part]
impl ItemPart for Clearer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != CLEARER {
            return None;
        }
        let kind = Kind::of(&game.native_block(event.pos))?;
        game.native_with_mod_block_entity(event.pos, |other| {
            let mut state = load(&other.nbt, kind);
            state.routes.targets.clear();
            machine::store(&mut other.nbt, &state);
        });
        game.native_chat("Destination list now cleared.");
        game.answer()
    }
}

fn link(game: &mut Game<'_>, stack: &ItemStack, pos: [i32; 3]) {
    let Some(saved) = saved_pos(stack) else {
        return;
    };
    let dimension = game.level.dimension_id().to_string();
    let far = saved
        .iter()
        .zip(pos)
        .any(|(s, p)| (s - p).abs() > MAX_DISTANCE);
    if custom(stack, "dimension").as_deref() != Some(dimension.as_str()) || far {
        game.native_chat("Linked container is either too far or is in a different dimension.");
        return;
    }
    let Some(kind) = Kind::of(&game.native_block(saved)) else {
        game.native_chat("Can no longer find linked container.");
        return;
    };
    let Some(reagent) = reagent_of(stack) else {
        return;
    };
    let offset = [pos[0] - saved[0], pos[1] - saved[1], pos[2] - saved[2]];
    let added = game
        .native_with_mod_block_entity(saved, |other| {
            let mut state = load(&other.nbt, kind);
            let added = state.routes.add(reagent, offset, kind.max_routes());
            if added {
                machine::store(&mut other.nbt, &state);
            }
            added
        })
        .unwrap_or(false);
    if added {
        game.native_chat(&format!(
            "Container is now linked. Transmitting: {}",
            reagent.id()
        ));
    } else {
        game.native_chat("Linked container has no connections remaining!");
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("alchemy_reagent")
        .blocks(&["alchemic_calcinator", "crystal_belljar", "alchemy_relay"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Reagents) {
        log::error!("{RELAY}: {error:?}");
    }
    let dust = r.particle_key("minecraft:dust");
    if let Err(error) = r.block_entity_part(&entity, relay_render::RelayLook { dust }) {
        log::error!("{RELAY}: {error:?}");
    }

    let block = r.block_key(CALCINATOR);
    r.block_container(
        &block,
        ModContainer {
            slots: 2,
            faces: std::array::from_fn(|_| vec![0, 1]),
            inputs: vec![0, 1],
            outputs: vec![],
            menu: None,
        },
    );
    r.block_part(block, Calcinator);
    let belljar = r.block_key(BELLJAR);
    r.block_part(belljar, Belljar);
    let segmenter = r.item_key(SEGMENTER);
    r.item_part(segmenter, Segmenter);
    let crystal = r.item_key(CRYSTAL);
    r.item_part(crystal, Crystal);
    let clearer = r.item_key(CLEARER);
    r.item_part(clearer, Clearer);
}
