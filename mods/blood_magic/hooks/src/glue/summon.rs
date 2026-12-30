use mod_api::*;
use rekkit_core::inventory::ItemStack as Shown;
use rekkit_hooks::Game;
use rekkit_hooks::game::{self, Stack};
use rekkit_hooks::{bridge, machine};

use blood_magic::demon::summon::{self, INTERVAL, RECIPES, TOTAL};

use super::{acts, registry};

const PLINTH: &str = "blood_magic:arcane_plinth";
const PEDESTAL: &str = "blood_magic:arcane_pedestal";
const LIGHTNING: &str = "minecraft:lightning_bolt";

const LOOK_EVERY: i64 = 20;

const SHOWN: &str = "Shown";

const SPIN_TICKS: i64 = 32_766;
const SPIN_DEGREES: f32 = 72_000.0 / SPIN_TICKS as f32;

struct State {
    active: bool,
    paradigm: bool,
    progress: i32,
    recipe: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            active: false,
            paradigm: true,
            progress: 0,
            recipe: -1,
        }
    }
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    }
}

fn flag(nbt: &Compound, key: &str) -> Option<bool> {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        _ => None,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn put_flag(nbt: &mut Compound, key: &str, value: bool) {
    nbt.insert(key.into(), Tag::Byte(i8::from(value)));
}

impl State {
    fn load(nbt: &Compound) -> Self {
        Self {
            active: flag(nbt, "Active").unwrap_or(false),
            paradigm: flag(nbt, "Paradigm").unwrap_or(true),
            progress: int(nbt, "Progress").unwrap_or(0),
            recipe: int(nbt, "Recipe").unwrap_or(-1),
        }
    }

    fn store(&self, nbt: &mut Compound) {
        put_flag(nbt, "Active", self.active);
        put_flag(nbt, "Paradigm", self.paradigm);
        put_int(nbt, "Progress", self.progress);
        put_int(nbt, "Recipe", self.recipe);
    }
}

fn one_slot() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: vec![0],
        menu: None,
    }
}

fn takes(event: &CanPlaceItemEvent<'_>) -> Option<bool> {
    let slot = event.entity.items.get(event.slot as usize)?;
    Some(slot.is_none())
}

fn note(game: &Game<'_>, items: &[Option<ItemStack>], nbt: &mut Compound) -> bool {
    let held = items.first().and_then(Option::as_ref);
    let held = held.map(|held| bridge::stack(&game.stack(held)));
    machine::put(nbt, SHOWN, &held)
}

fn sent(nbt: &Compound) -> Compound {
    let mut sent = Compound::default();
    let held = machine::get::<Option<Shown>>(nbt, SHOWN).flatten();
    machine::put(&mut sent, SHOWN, &held);
    sent
}

fn draw_held(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, plinth: bool) {
    let Some(held) = machine::get::<Option<Shown>>(&event.entity.nbt, SHOWN).flatten() else {
        return;
    };
    let stack = bridge::engine_stack(&held);
    let key = Identifier::parse(&stack.item).ok();
    let key = key.and_then(|id| host.item_key(&id));
    let Some(item) = key.and_then(|key| game::build(key, &stack)) else {
        return;
    };
    let is_block = host.block_key(&stack.item).is_some();
    let (at, scale) = match (plinth, is_block) {
        (false, true) => ([0.5, 0.9, 0.5], 0.9),
        (false, false) => ([0.5, 0.8, 0.5], 0.65),
        (true, true) => ([0.5, 0.9, 0.5], 1.0),
        (true, false) => ([0.5, 0.85, 0.3125], 0.65 * 2.222_222_3),
    };
    let draw = &mut *event.draw;
    let ticks = draw.game_time().rem_euclid(SPIN_TICKS) as f32 + draw.partial();
    draw.push();
    draw.translate(at);
    draw.scale([scale; 3]);
    if !plinth {
        draw.rotate_about([0.0, 1.0, 0.0], ticks * SPIN_DEGREES, [0.0; 3]);
    } else if !is_block {
        draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
    }
    if is_block {

        draw.translate([0.0, -3.0 / 16.0, 0.0]);
    }
    draw.item(&item, ItemDisplayContext::Ground, None, 0);
    draw.pop();
}

fn place(
    host: &mut dyn ServerHost,
    event: &mut UseItemOnEvent<'_>,
    block: &str,
) -> Option<InteractionResult> {
    let pos = event.click.pos;
    let held = event.click.stack.as_ref()?;
    let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
    if game.native_block(pos) != block || game.is_sneaking() {
        return None;
    }
    if game.item_slot(pos, 0).is_some() {
        return Some(InteractionResult::Success);
    }
    let one = Stack {
        count: 1,
        ..game.stack(held)
    };
    let engine = game.engine(&one)?;
    if !game.set_item_slot(pos, 0, Some(engine)) {
        return None;
    }
    if !game.consume_held() {
        game.set_item_slot(pos, 0, None);
        return None;
    }
    Some(InteractionResult::Success)
}

fn take(
    host: &mut dyn ServerHost,
    event: &mut UseWithoutItemEvent<'_>,
    block: &str,
) -> Option<InteractionResult> {
    let pos = event.click.pos;
    if event.click.stack.is_some_and(|held| held.count() > 0) {
        return None;
    }
    let mut game = Game::new(host)?.with_player(event.click.player, None);
    if game.native_block(pos) != block || game.is_sneaking() {
        return None;
    }
    let slot = game.item_slot(pos, 0)?;
    let stack = game.stack(&slot);
    if !game.set_item_slot(pos, 0, None) {
        return None;
    }
    game.set_held(&stack);
    Some(InteractionResult::Success)
}

fn compose(game: &Game<'_>, base: [i32; 3], paradigm: bool) -> [[Option<String>; 6]; 3] {
    let mut have: [[Option<String>; 6]; 3] = Default::default();
    let mut filled = [0usize; 3];
    for (ring, p) in summon::pedestals(base, paradigm) {
        if game.native_block(p) != PEDESTAL || filled[ring] == 6 {
            continue;
        }
        have[ring][filled[ring]] = game.item_slot(p, 0).map(|s| game.stack(&s).item);
        filled[ring] += 1;
    }
    have
}

fn take_one(game: &mut Game<'_>, base: [i32; 3], paradigm: bool, ring: usize, item: &str) -> bool {
    for (r, p) in summon::pedestals(base, paradigm) {
        if r != ring || game.native_block(p) != PEDESTAL {
            continue;
        }
        let Some(slot) = game.item_slot(p, 0) else {
            continue;
        };
        let stack = game.stack(&slot);
        if stack.item != item {
            continue;
        }
        let next = if stack.count > 1 {
            let rest = Stack {
                count: stack.count - 1,
                ..stack
            };
            match game.engine(&rest) {
                Some(stack) => Some(stack),
                None => return false,
            }
        } else {
            None
        };
        if !game.set_item_slot(p, 0, next) {
            return false;
        }
        let at = p.map(f64::from);
        let dimension = game.level.dimension_id();
        let _ = game
            .host
            .summon(dimension, LIGHTNING, at, Compound::default());
        acts::pale_dust(game, p);
        return true;
    }
    false
}

fn advance(game: &mut Game<'_>, pos: [i32; 3], st: &mut State) {
    let Some(recipe) = usize::try_from(st.recipe).ok().and_then(|i| RECIPES.get(i)) else {
        st.active = false;
        st.progress = 0;
        return;
    };
    if st.progress >= TOTAL {
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 1.0,
            f64::from(pos[2]) + 0.5,
        ];
        if let Some(body) = game.host.summon(
            game.level.dimension_id(),
            recipe.entity,
            at,
            Compound::default(),
        ) {
            super::demon::provoke(body);

            let source = game.host.entity(body);
            let _ = game.level.explode(
                game.host,
                source,
                at,
                3.0,
                false,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            );
            st.active = false;
            st.progress = 0;
        }
        return;
    }
    if st.progress % INTERVAL == 0 {
        let (ring, slot) = summon::step_slot(st.progress);
        match recipe.rings[ring][slot] {
            None => st.progress += INTERVAL,
            Some(item) => {
                if take_one(game, pos, st.paradigm, ring, item) {
                    st.progress += 1;
                }
            }
        }
    } else {
        st.progress += 1;
    }
}

struct PedestalPart;

#[mod_api::horizon_part]
impl BlockPart for PedestalPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        place(host, event, PEDESTAL)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        take(host, event, PEDESTAL)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PedestalPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        takes(event)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(sent(&event.entity.nbt))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        draw_held(host, event, false);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut nbt = event.entity.nbt.clone();
        if note(&game, &event.entity.items, &mut nbt) {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
            game.sync(event.pos);
        }
    }
}

struct PlinthPart;

#[mod_api::horizon_part]
impl BlockPart for PlinthPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        place(host, event, PLINTH)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let taken = take(host, event, PLINTH)?;

        let mut game = Game::new(host)?;
        game.native_with_mod_block_entity(event.click.pos, |other| {
            put_flag(&mut other.nbt, "Active", false);
        });
        Some(taken)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PlinthPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        takes(event)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(sent(&event.entity.nbt))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        draw_held(host, event, true);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != PLINTH {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let before = event.entity.nbt.clone();
        let mut nbt = before.clone();
        let mut st = State::load(&nbt);
        let orb = event.entity.items.first().cloned().flatten();
        let level = orb
            .as_ref()
            .and_then(|o| registry::tier_of(&game.item_id(o.item())));
        if let Some(level) = level {
            if st.active {
                advance(&mut game, pos, &mut st);
            } else if game.game_time() % LOOK_EVERY == 0 {
                for paradigm in [true, false] {
                    let have = compose(&game, pos, paradigm);
                    if let Some(index) = summon::find(level, &have) {
                        st.active = true;
                        st.paradigm = paradigm;
                        st.progress = 0;
                        st.recipe = index as i32;
                        break;
                    }
                }
            }
        }
        st.store(&mut nbt);
        if note(&game, &event.entity.items, &mut nbt) {
            game.sync(pos);
        }
        if nbt == before {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let pedestal = r.block_key(PEDESTAL);
    let pedestal_entity = r
        .block_entity_type("arcane_pedestal")
        .blocks(&["arcane_pedestal"])
        .build();
    if let Err(error) = r.block_entity_part(&pedestal_entity, PedestalPart) {
        log::error!("{PEDESTAL}: {error:?}");
    }
    r.block_container(&pedestal, one_slot());

    let plinth = r.block_key(PLINTH);
    let plinth_entity = r
        .block_entity_type("arcane_plinth")
        .blocks(&["arcane_plinth"])
        .build();
    if let Err(error) = r.block_entity_part(&plinth_entity, PlinthPart) {
        log::error!("{PLINTH}: {error:?}");
    }
    r.block_container(&plinth, one_slot());
}
