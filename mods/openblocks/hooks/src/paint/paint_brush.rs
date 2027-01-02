use mod_api::serde_json::{Value, json};
use mod_api::*;
use ox::paint::Side;
use ox::paint::canvas::is_canvas;
use ox::paint::colours::{Colour, hex};
use ox::paint::layers::WHITE;
use ox::paint::paint_brush::{LOOT, MOST_DAMAGE, worn};
use ox::transport::elevator::Colour as ElevatorColour;
use rekkit_hooks::game::Game;

use super::canvas;
use crate::transport::elevator;

pub const BRUSH: &str = "openblocks:paint_brush";

pub const COLOUR: &str = "color";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const TINT: &str = "openblocks:paint";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let brush = r.item_key(BRUSH);
    r.item_part(brush, Brush);
}

pub fn item_data(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

pub fn set_item_data(stack: &mut ItemStack, data: Compound) {
    let mut patch = Compound::default();
    if data.is_empty() {
        let gone = Tag::Compound(Compound::default());
        patch.insert(format!("!{CUSTOM_DATA}").as_str().into(), gone);
    } else {
        patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    }
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the paint of an item could not be written: {error:?}");
    }
}

pub fn number(data: &Compound, name: &str) -> Option<i32> {
    match data.get(&name.into())? {
        Tag::Byte(number) => Some((*number).into()),
        Tag::Short(number) => Some((*number).into()),
        Tag::Int(number) => Some(*number),
        _ => None,
    }
}

pub fn colour_of(stack: &ItemStack) -> Option<u32> {
    number(&item_data(stack)?, COLOUR).map(|colour| colour as u32 & WHITE)
}

pub fn set_colour(stack: &mut ItemStack, colour: Option<u32>) {
    let mut data = item_data(stack).unwrap_or_default();
    match colour {
        Some(colour) => data.insert(COLOUR.into(), Tag::Int(colour as i32)),
        None => data.remove(&COLOUR.into()),
    };
    set_item_data(stack, data);
}

pub fn register_item_tint_sources(event: &mut RegisterItemTintSourcesEvent<'_>) {
    event.sources.push(TINT.into());
}

pub fn item_tint_source(event: &mut ItemTintSourceEvent<'_>) {
    if event.source != TINT {
        return;
    }
    let plain = || match event.config {
        Tag::Compound(config) => number(config, "default").map_or(WHITE, |plain| plain as u32),
        _ => WHITE,
    };
    event.color = 0xFF00_0000 | colour_of(event.stack).unwrap_or_else(plain) & WHITE;
}

pub fn colour_line(event: &mut TooltipEvent<'_>, colour: u32) {
    const GREY: u32 = 0xFFAA_AAAA;
    event.lines.push((Text::literal(hex(colour)), GREY));
}

pub fn in_chests() -> Vec<Value> {
    let brush = |colour: u32| {
        json!({
            "type": "minecraft:item",
            "name": BRUSH,
            "modifier": {
                "type": "minecraft:set_components",
                "components": { CUSTOM_DATA: { COLOUR: colour } },
            },
        })
    };
    LOOT.map(brush).into()
}

struct Brush;

#[mod_api::horizon_part]
impl ItemPart for Brush {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            used(host, event);
        }
        Some(InteractionResult::Success)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(colour) = colour_of(event.stack) {
            colour_line(event, colour);
        }
    }

    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }
}

fn used(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<()> {
    let colour = colour_of(event.stack).filter(|_| event.stack.damage() <= MOST_DAMAGE)?;
    let side = canvas::side_of(event.face)?;
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let sneaks = game.is_sneaking();
    canvas::make(&mut game, event.pos);
    if !recolour(&mut game, event.pos, side, sneaks, colour) {
        return None;
    }
    super::heard(&mut game, "minecraft:entity.slime.squish_small", 0.1, 0.8);
    if game.is_creative() {
        return None;
    }
    let player = game.host.player(event.player)?;
    let mut whole = event.stack.clone();
    whole.set_damage(0);
    let hurt = whole.hurt_and_break(game.host, game.level, 1, Some(player));
    if hurt.ok()?.is_some_and(|stack| stack.damage() == 0) {
        return None;
    }
    let mut left = event.stack.clone();
    if let Some(damage) = worn(left.damage()) {
        left.set_damage(damage);
    } else {
        set_colour(&mut left, None);
        left.set_damage(0);
    }
    let living = game.host.living(player.entity())?;
    let _ = living.set_hand_item(game.host, event.hand, Some(left));
    None
}

fn recolour(game: &mut Game, pos: [i32; 3], side: Side, sneaks: bool, colour: u32) -> bool {
    let block = game.native_block(pos);
    if is_canvas(&block) {
        return canvas::paint(game, pos, side, sneaks, colour);
    }
    let Some(near) = Colour::nearest(colour) else {
        return false;
    };
    if block == elevator::ELEVATOR || block == elevator::ROTATING {
        let colour = ElevatorColour::of_kind(near.block_number().into());
        return elevator::recolour(game, pos, colour);
    }
    let wool = |colour: Colour| format!("minecraft:{}_wool", colour.name());
    let now = Colour::all().find(|&colour| wool(colour) == block);
    now.is_some_and(|now| now != near) && game.set_block(pos, &wool(near))
}
