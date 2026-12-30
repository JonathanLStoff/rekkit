//! The candle and its stump (`BlockCandle`, `TileCandle`, `BlockStump`).

use mod_api::*;
use rekkit_hooks::{Game, Stack, component_text, game};
use std::sync::Arc;

const CANDLE: &str = "forestry:candle";
const STUMP: &str = "forestry:candle_stump";
const COLOUR: &str = "colour";
const WHITE: i32 = 0xFF_FFFF;
const LIGHTERS: [&str; 3] = [
    "minecraft:flint_and_steel",
    "minecraft:flint",
    "minecraft:torch",
];
/// The state's red, green and blue: the top three bits of each.
const SHOWN: [(&str, i32); 3] = [("red", 16), ("green", 8), ("blue", 0)];
const DYES: [(&str, i32); 16] = [
    ("minecraft:white_dye", WHITE),
    ("minecraft:orange_dye", 0xDB_7D3E),
    ("minecraft:magenta_dye", 0xFF_14FF),
    ("minecraft:light_blue_dye", 0x6B_8AC9),
    ("minecraft:yellow_dye", 0xFF_FF14),
    ("minecraft:lime_dye", 0x14_FF14),
    ("minecraft:pink_dye", 0xD0_8499),
    ("minecraft:gray_dye", 0x4A_4A4A),
    ("minecraft:light_gray_dye", 0x9A_A1A1),
    ("minecraft:cyan_dye", 0x14_FFFF),
    ("minecraft:purple_dye", 0x7E_3DB5),
    ("minecraft:blue_dye", 0x14_14FF),
    ("minecraft:brown_dye", 0x4F_321F),
    ("minecraft:green_dye", 0x35_461B),
    ("minecraft:red_dye", 0x96_3430),
    ("minecraft:black_dye", 0x14_1414),
];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("candle").blocks(&["candle"]).build();
    if let Err(error) = r.block_entity_part(&entity, Candle) {
        log::error!("{CANDLE}: {error:?}");
    }
    let stump = r.block_key(STUMP);
    r.block_part(stump, Stump);
}

/// `TileCandle.addColour`; the original's green is made of the reds.
fn mix(own: i32, dye: i32) -> i32 {
    let red = ((own >> 16 & 255) + (dye >> 16 & 255)) / 2;
    let blue = ((own & 255) + (dye & 255)) / 2;
    red << 16 | red << 8 | blue
}

fn colour_in(nbt: &Compound) -> i32 {
    match nbt.get(&COLOUR.into()) {
        Some(Tag::Int(rgb)) => rgb & WHITE,
        _ => WHITE,
    }
}

/// What a candle's item remembers: its colour, and whether it burns.
fn kept(stack: &Stack) -> (i32, bool) {
    let all = stack.extra.as_deref().and_then(component_text::read);
    let part = |name: &str| match all.as_ref()?.get(&name.into())? {
        Tag::Compound(part) => Some(part),
        _ => None,
    };
    let colour = part("minecraft:custom_data").map_or(WHITE, colour_in);
    let lit = part("minecraft:block_state").and_then(|state| state.get(&"lit".into()));
    (colour, lit == Some(&Tag::String("true".into())))
}

fn is_lit(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block_property(pos, "lit").as_deref() == Some("true")
}

fn paint(game: &mut Game, pos: [i32; 3], rgb: i32) {
    let saved = game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(COLOUR.into(), Tag::Int(rgb));
    });
    if saved.is_none() {
        return;
    }
    // shortcut: the drawn colour has 8 steps a channel, until a tint can read the block entity
    for (name, shift) in SHOWN {
        let step = (rgb >> shift & 255) >> 5;
        game.native_set_block_property(pos, name, &step.to_string());
    }
}

/// `BlockCandle.onBlockActivated`; false if the click does nothing.
fn click(game: &mut Game, pos: [i32; 3], held: Option<&Stack>) -> bool {
    let lit = is_lit(game, pos);
    let mut toggle = lit || held.is_some_and(|held| LIGHTERS.contains(&held.item.as_str()));
    let mut hit = false;
    if let Some(held) = held {
        let dye = DYES.iter().find(|(dye, _)| *dye == held.item);
        if held.item == CANDLE {
            let (colour, burns) = kept(held);
            if burns {
                toggle = true;
            } else {
                paint(game, pos, colour);
            }
            hit = true;
        } else if let Some(&(_, dye)) = dye {
            let own = game.native_with_mod_block_entity(pos, |entity| colour_in(&entity.nbt));
            paint(
                game,
                pos,
                if lit {
                    dye
                } else {
                    mix(own.unwrap_or(WHITE), dye)
                },
            );
            toggle = false;
            hit = true;
        }
    }
    if toggle {
        game.native_set_block_property(pos, "lit", if lit { "false" } else { "true" });
    }
    hit || toggle
}

struct Candle;

#[mod_api::horizon_part]
impl BlockPart for Candle {
    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        let state = host.block_state_string(event.state)?;
        Some(if state.contains("lit=true") { 14 } else { 0 })
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let mut game = Game::at(host, event.level);
        let Some(stack) = event.stack.map(|stack| game.stack(stack)) else {
            return;
        };
        let (colour, lit) = kept(&stack);
        if colour != WHITE {
            paint(&mut game, event.pos, colour);
        }
        if lit && !is_lit(&game, event.pos) {
            game.native_set_block_property(event.pos, "lit", "true");
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has one hand; the empty off hand would put the candle out again.
        if event.click.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);
        let held = game.held().cloned();
        click(&mut game, event.click.pos, held.as_ref()).then_some(InteractionResult::Success)
    }

    /// An empty hand puts a lit one out.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        click(&mut game, event.click.pos, None).then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Candle {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}

/// `getCandleDrop`: the item keeps the colour and burns on (`Hooks::block_drops`).
pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    let Some(nbt) = event
        .block_entity
        .and_then(|entity| level.block_entity_data(entity))
    else {
        return;
    };
    let colour = colour_in(&nbt);
    let lit = level.state_property(event.state, "lit") == Some("true");
    if colour == WHITE && !lit {
        return;
    }
    let mut all = Compound::default();
    if colour != WHITE {
        let mut data = Compound::default();
        data.insert(COLOUR.into(), Tag::Int(colour));
        all.insert("minecraft:custom_data".into(), Tag::Compound(data));
    }
    if lit {
        let mut state = Compound::default();
        state.insert("lit".into(), Tag::String("true".into()));
        all.insert("minecraft:block_state".into(), Tag::Compound(state));
    }
    let extra = component_text::write(&all);
    for drop in event.drops.iter_mut() {
        let stack = Stack {
            item: CANDLE.into(),
            count: drop.stack.count(),
            damage: 0,
            extra: extra.clone(),
        };
        if let Some(made) = game::build(drop.stack.item(), &stack) {
            drop.stack = made;
        }
    }
}

struct Stump;

#[mod_api::horizon_part]
impl BlockPart for Stump {
    /// `BlockStump.onBlockActivated`: it becomes a burning candle, a black one.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);
        let lights = LIGHTERS.contains(&game.held()?.item.as_str());
        if !lights || !game.set_block(pos, CANDLE) {
            return None;
        }
        paint(&mut game, pos, 0);
        game.native_set_block_property(pos, "lit", "true");
        Some(InteractionResult::Success)
    }
}

struct Wax;

impl BlockTintSource for Wax {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        SHOWN.iter().fold(0xFF00_0000, |rgb, (name, shift)| {
            let step = state.property(metadata, name).ok().flatten();
            let step: u32 = step.and_then(|step| step.parse().ok()).unwrap_or(7);
            rgb | (step * 255 / 7) << shift
        })
    }
}

/// `Hooks::register_block_tint_sources`.
pub fn tints(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    let wax = vec![TintLayer::Source(Arc::new(Wax))];
    event.sources.register(wax, vec![CANDLE.into()]);
}
