use crate::knowledge;
use crate::research_screen::{OP_COMBINE, OP_PLACE, OP_REMOVE, screen};
use crate::stack;
use mod_api::*;
use rekkit_hooks::{Entity, Game, Stack};
use tc::aspect::{ASPECTS, AspectList};
use tc::puzzle::{Cell, Hex, Note, Table, combine};
use tc::trees::Dice;

pub const TABLE: &str = "thaumrust_4:table";
pub const BLOCK: &str = "thaumrust_4:research_table";
const TOOLS: &str = "thaumrust_4:scribing_tools";
const NOTE_KEY: &str = "note";
const INK: usize = 0;
const PAPER: usize = 1;
const FACINGS: [(&str, [i32; 3]); 4] = [
    ("north", [0, 0, -1]),
    ("east", [1, 0, 0]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
];
const RESEARCHER1: &str = "researcher1";
const RESEARCHER2: &str = "researcher2";

struct Roll(u64);

impl Dice for Roll {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 % u64::from(bound.max(1))).unwrap_or(0)
    }
}

fn roll() -> Roll {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |time| time.as_nanos() as u64);
    Roll(seed | 1)
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(BLOCK, SlotRules);
    let entity = r
        .block_entity_type("research_table")
        .blocks(&["research_table"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Research) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
    let learn_at = r.block_key(BLOCK);
    r.block_part(learn_at, Learn);
    let form_at = r.block_key(TABLE);
    r.block_part(form_at, Form);
}

fn container() -> ModContainer {
    ModContainer {
        slots: 2,
        menu: Some(BLOCK.into()),
        inputs: vec![INK, PAPER],
        outputs: vec![PAPER],
        faces: std::array::from_fn(|_| vec![INK, PAPER]),
    }
}

fn is_tools(host: &dyn Host, stack: &ItemStack) -> bool {
    stack.item().id(host) == TOOLS
}

fn is_paper(stack: &ItemStack) -> bool {
    stack::read::<Note>(stack, NOTE_KEY).is_some_and(|note| !note.complete)
}

fn step(at: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [at[0] + by[0], at[1] + by[1], at[2] + by[2]]
}

fn facing_delta(name: &str) -> Option<[i32; 3]> {
    FACINGS.iter().find(|(n, _)| *n == name).map(|(_, d)| *d)
}

fn index(tag: &str) -> i32 {
    ASPECTS
        .iter()
        .position(|aspect| aspect.tag == tag)
        .map_or(-1, |i| i as i32)
}

fn spend_ink(host: &mut dyn ServerHost, slot: &mut Option<ItemStack>) -> bool {
    let Some(tools) = slot.as_ref() else {
        return false;
    };
    let Some(game) = Game::new(host) else {
        return false;
    };
    let mut next = game.stack(tools);
    next.damage += 1;
    let Some(built) = game.engine(&next) else {
        return false;
    };
    *slot = Some(built);
    true
}

fn act(host: &mut dyn ServerHost, player: u128, items: &mut [Option<ItemStack>], code: i32) {
    let op = (code >> 16) & 0xff;
    if !(OP_PLACE..=OP_COMBINE).contains(&op) {
        return;
    }
    let a = ((code >> 8) & 0xff) as usize;
    let b = (code & 0xff) as usize;
    let Some(mut note) = items[PAPER]
        .as_ref()
        .and_then(|paper| stack::read::<Note>(paper, NOTE_KEY))
    else {
        return;
    };
    if note.complete || (op != OP_COMBINE && items[INK].is_none()) {
        return;
    }
    let mut ink = items[INK].clone();
    if op != OP_COMBINE && !spend_ink(host, &mut ink) {
        return;
    }
    let hex = Hex {
        q: (b / 16) as i32 - 8,
        r: (b % 16) as i32 - 8,
    };
    let tag = |i: usize| ASPECTS.get(i).map(|aspect| aspect.tag);
    let outcome = knowledge::change(host, player, |know| {
        let researcher1 = know.research.contains(RESEARCHER1);
        let researcher2 = know.research.contains(RESEARCHER2);
        let mut bonus = AspectList::new();
        let mut table = Table {
            pools: &mut know.pools,
            bonus: &mut bonus,
            discovered: &mut know.discovered,
            researcher1,
            researcher2,
        };
        let mut dice = roll();
        let done = match op {
            OP_PLACE => tag(a).is_some_and(|t| note.place(hex, t, &mut table, &mut dice).is_ok()),
            OP_REMOVE => note.remove(hex, &mut table, &mut dice).unwrap_or(false),
            _ => tag(a)
                .zip(tag(b))
                .is_some_and(|(x, y)| combine(x, y, &mut table).is_some()),
        };
        done.then_some(note)
    });
    let Some(Some(note)) = outcome else {
        return;
    };
    if let Some(paper) = items[PAPER].as_mut() {
        stack::write(paper, NOTE_KEY, &note);
    }
    if op != OP_COMBINE {
        items[INK] = ink;
    }
}

fn tick(entity: &mut Entity) {
    let note = entity.items[PAPER]
        .as_ref()
        .and_then(|paper| stack::read::<Note>(paper, NOTE_KEY));
    let mut data = vec![
        i32::from(note.is_some()),
        i32::from(note.as_ref().is_some_and(|note| note.complete)),
        i32::from(entity.items[INK].is_some()),
    ];
    for (hex, cell) in note.iter().flat_map(|note| note.grid.iter()) {
        let (kind, tag) = match cell {
            Cell::Empty => (0, None),
            Cell::Fixed(tag) => (1, Some(tag.as_str())),
            Cell::Placed(tag) => (2, Some(tag.as_str())),
        };
        data.extend([hex.q, hex.r, kind, tag.map_or(-1, index)]);
    }
    entity.data = data;
}

fn learn(host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let held = event.click.stack?;
    let note = stack::read::<Note>(held, NOTE_KEY)?;
    if !note.complete {
        return None;
    }
    let player = event.click.player;
    let book = knowledge::book();
    let done = knowledge::change(host, player, |know| book.complete(&note.key, know))?;
    if done {
        Game::new(host)?
            .with_player(player, Some(held))
            .consume_held();
    }
    Some(InteractionResult::Success)
}

fn form(host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let held = event.click.stack?;
    if !is_tools(&*host, held) {
        return None;
    }
    let pos = event.click.pos;
    let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
    if game.native_block(pos) != TABLE {
        return None;
    }
    let (name, delta) = FACINGS
        .into_iter()
        .find(|&(_, by)| game.native_block(step(pos, by)) == TABLE)?;
    game.set_block_with(pos, BLOCK, &[("facing", name), ("part", "left")]);
    game.set_block_with(
        step(pos, delta),
        BLOCK,
        &[("facing", name), ("part", "right")],
    );
    game.set_item_slot(pos, INK as u32, Some(held.clone()));
    game.set_held(&Stack {
        item: "minecraft:air".into(),
        count: 0,
        damage: 0,
        extra: None,
    });
    game.play_sound(
        "minecraft:ui.button.click",
        pos.map(|c| f64::from(c) + 0.5),
        0.15,
        0.5,
    );
    Some(InteractionResult::Success)
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    let Some(delta) = game
        .native_block_property(pos, "facing")
        .as_deref()
        .and_then(facing_delta)
    else {
        return;
    };
    let is_main = game.native_block_property(pos, "part").as_deref() == Some("left");
    let (main, other) = if is_main {
        (pos, step(pos, delta))
    } else {
        (step(pos, [-delta[0], -delta[1], -delta[2]]), pos)
    };
    let contents: Vec<ItemStack> = game.item_slots(main).into_iter().flatten().collect();
    for held in &contents {
        let stack = game.stack(held);
        game.pop_resource(main, stack);
    }
    game.pop_resource(
        main,
        Stack {
            item: TABLE.into(),
            count: 2,
            damage: 0,
            extra: None,
        },
    );
    let partner = if is_main { other } else { main };
    game.set_block(partner, TABLE);
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= match event.slot {
            INK => is_tools(host, event.stack),
            PAPER => is_paper(event.stack),
            _ => true,
        };
    }
}

struct Research;

#[mod_api::horizon_part]
impl BlockEntityPart for Research {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        act(
            host,
            event.context.player,
            &mut event.entity.items,
            event.context.id,
        );
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        crate::research_screen::click(event)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        crate::research_screen::draw(event);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Research {}

struct Learn;

#[mod_api::horizon_part]
impl BlockPart for Learn {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        learn(host, event)
    }
}

struct Form;

#[mod_api::horizon_part]
impl BlockPart for Form {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        form(host, event)
    }
}
