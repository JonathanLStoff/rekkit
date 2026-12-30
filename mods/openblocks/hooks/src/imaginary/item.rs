//! The pencil and the crayon (`ItemImaginary`): one item, a crayon when it has a `Color`.

use mod_api::*;
use ox::base::config::settings;
use ox::gadgets::devnull::{Clicked, cell};
use ox::imaginary::block_entity::facing;
use ox::imaginary::colours::hex;
use ox::imaginary::item::uses_text;
use ox::imaginary::modes::{Click, Mode, click, crafted, placed, uses};
use ox::imaginary::rule::Drawing;
use rekkit_hooks::game::Game;

use super::block_entity::{self, IMAGINARY, colour, number};

const CUSTOM_DATA: &str = "minecraft:custom_data";
const USES: &str = "Uses";
const MODE: &str = "Mode";
const COLOUR: &str = "Color";
/// The mod's own node of the item model, and its colour.
const TINT: &str = "openblocks:drawing_colour";
const PLACED: &str = "openblocks:crayon.place";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(IMAGINARY);
    r.item_part(item, Drawer);
}

pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    if event.item == IMAGINARY {
        event
            .components
            .insert("minecraft:max_stack_size".into(), 1.into());
    }
}

pub fn custom_data(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

/// `stack` with its custom data changed.
pub fn with_data(stack: &ItemStack, change: impl FnOnce(&mut Compound)) -> Option<ItemStack> {
    let mut data = custom_data(stack).unwrap_or_default();
    change(&mut data);
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    let mut stack = stack.clone();
    match stack.apply_components(&patch) {
        Ok(_) => Some(stack),
        Err(error) => {
            log::error!("{IMAGINARY}: the item could not be changed: {error:?}");
            None
        }
    }
}

fn with_uses(stack: &ItemStack, uses: f32) -> Option<ItemStack> {
    with_data(stack, |data| {
        data.insert(USES.into(), Tag::Float(uses.to_bits()));
    })
}

/// A pencil, or a crayon of a colour, with so many uses.
pub fn made(item: ItemKey, colour: Option<i32>, uses: f32) -> Option<ItemStack> {
    let stack = with_uses(&ItemStack::new(item, 1)?, uses)?;
    match colour {
        Some(colour) => with_data(&stack, |data| {
            data.insert(COLOUR.into(), Tag::Int(colour));
        }),
        None => Some(stack),
    }
}

pub fn full(host: &dyn Host, colour: Option<i32>) -> Option<ItemStack> {
    let item = host.item_key(&Identifier::parse(IMAGINARY).ok()?)?;
    made(item, colour, settings().imaginary.number_of_uses)
}

/// What a stack says about itself.
pub struct Held {
    pub colour: Option<i32>,
    pub uses: f32,
    pub mode: Mode,
}

pub fn read(stack: &ItemStack) -> Held {
    let data = custom_data(stack).unwrap_or_default();
    Held {
        colour: colour(&data),
        uses: uses(number(&data, USES).unwrap_or(0.0) as f32),
        mode: Mode::of(number(&data, MODE).unwrap_or(0.0) as i64),
    }
}

pub fn drawing(stack: &ItemStack) -> Drawing {
    let held = read(stack);
    Drawing {
        colour: held.colour,
        inverted: held.mode.is_inverted(),
    }
}

struct Drawer;

/// The cell a click on a block draws in, on either side.
fn room(host: &dyn Host, level: LevelRef, event: &UseOnEvent<'_>) -> Option<[i32; 3]> {
    let states = host.block_states();
    let old = level.block_state(host, event.pos)?;
    let id = old.block().id(host);
    let clicked = if id == "minecraft:snow" && states.replaceable(old) == Some(true) {
        Clicked::Snow
    } else if states.replaceable(old) == Some(true) {
        Clicked::Replaceable
    } else {
        Clicked::Other
    };
    let (pos, _) = cell(event.pos, event.face, clicked);
    let there = level.block_state(host, pos)?;
    (states.replaceable(there) == Some(true)).then_some(pos)
}

/// Draws the block. As in the original nobody is in its way, not even who draws it: a player may stand
/// in what they draw.
fn draw(host: &mut dyn ServerHost, event: &UseOnEvent<'_>, held: &Held) -> Option<()> {
    let level = host.level(host.dimension())?;
    let pos = room(&*host, level, event)?;
    let player = host.player(event.player)?;
    let face = match event.face {
        [0, -1, 0] => BlockFace::Down,
        [0, 1, 0] => BlockFace::Up,
        [0, 0, -1] => BlockFace::North,
        [0, 0, 1] => BlockFace::South,
        [-1, 0, 0] => BlockFace::West,
        _ => BlockFace::East,
    };
    if player.may_interact(&*host, pos) != Some(true)
        || player.may_use_item_at(&*host, pos, face, event.stack) != Some(true)
    {
        return None;
    }
    let [yaw, _] = player.entity().rotation(&*host)?;
    let block = host.block_key(IMAGINARY)?;
    let state = BlockState::of(
        &host.block_states(),
        block,
        &[
            StateConstraint::new("shape", held.mode.shape().name()),
            StateConstraint::new("facing", facing(yaw)),
            StateConstraint::new("view", "normal"),
        ],
    )
    .ok()?;
    let mut game = Game::at(host, level);
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if game.level.set_block(game.host, pos, state, flags) != Ok(true) {
        return None;
    }
    block_entity::save(&mut game, pos, drawing(event.stack));
    game.sync(pos);
    let middle = pos.map(|at| f64::from(at) + 0.5);
    game.play_sound(PLACED, middle, 0.75, 0.8);
    let creative = player.is_creative(&*game.host) == Some(true);
    if !creative {
        let left =
            placed(held.uses, held.mode, creative).and_then(|uses| with_uses(event.stack, uses));
        put(game.host, player, event.hand, left);
    }
    Some(())
}

fn put(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: Option<ItemStack>) {
    if let Some(living) = host.living(player.entity()) {
        let _ = living.set_hand_item(host, hand, stack);
    }
}

#[mod_api::horizon_part]
impl ItemPart for Drawer {
    /// Every answer ends the click here: after `Pass` the engine would place a plain block itself.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let held = read(event.stack);
        let drawn = match (click(held.uses, held.mode), host) {
            (Click::Nothing, HostSide::Client(_)) => false,
            (Click::Gone, HostSide::Client(_)) => true,
            (Click::Places, HostSide::Client(host)) => {
                let level = host.client_session().client_level()?;
                room(&*host, level, event).is_some()
            }
            (Click::Gone, HostSide::Server(host)) => {
                let player = host.player(event.player)?;
                put(host, player, event.hand, None);
                true
            }
            (which, HostSide::Server(host)) => {
                let drawn = which == Click::Places && draw(host, event, &held).is_some();
                if !drawn {
                    // The original goes on to the click in the air.
                    in_the_air(host, event.player, event.hand, event.stack);
                }
                drawn
            }
        };
        Some(if drawn {
            InteractionResult::Success
        } else {
            InteractionResult::Consume
        })
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            in_the_air(host, event.player, event.hand, event.stack);
        }
        // The original's click in the air moves no hand.
        Some(InteractionResult::Consume)
    }

    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let name = if read(event.stack).colour.is_some() {
            "item.openblocks.crayon"
        } else {
            "item.openblocks.pencil"
        };
        *event.name = Some(Text::translate(name, vec![]));
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xFFAA_AAAA;
        let held = read(event.stack);
        let uses = Text::literal(uses_text(held.uses));
        event
            .lines
            .push((Text::translate("openblocks.misc.uses", vec![uses]), GREY));
        if let Some(colour) = held.colour {
            event.lines.push((colour_line(colour), GREY));
        }
        event.lines.push((told(held.mode), GREY));
    }

    fn crafting_remainder(&self, _: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        *event.remainder = crafted(read(event.stack).uses)
            .and_then(|uses| with_uses(event.stack, uses))
            .and_then(|mut stack| stack.set_count(1).ok().map(|_| stack));
    }
}

/// An empty one goes, and a sneaking player changes the mode.
fn in_the_air(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    stack: &ItemStack,
) -> Option<()> {
    let held = read(stack);
    let player = host.player(player)?;
    if held.uses <= 0.0 {
        put(host, player, hand, None);
    } else if player.entity().is_shift_key_down(&*host) == Some(true) {
        let mode = held.mode.next();
        let changed = with_data(stack, |data| {
            data.insert(MODE.into(), Tag::Byte(mode.number()));
        })?;
        put(host, player, hand, Some(changed));
        let _ = player.tell(host, told(mode));
    }
    None
}

/// `Placement mode: Panel`.
fn told(mode: Mode) -> Text {
    let name = format!("openblocks.misc.mode.{}", mode.name());
    Text::translate("openblocks.misc.mode", vec![Text::translate(name, vec![])])
}

/// `Color: B3312C`, for the crayon and its glasses.
pub fn colour_line(colour: i32) -> Text {
    Text::translate("openblocks.misc.color", vec![Text::literal(hex(colour))])
}

pub fn register_item_models(event: &mut RegisterItemModelsEvent<'_>) {
    event.models.push(IMAGINARY.into());
}

/// The pencil or the crayon, and in a slot the sign of its mode over it.
pub fn item_model_update(event: &mut ItemModelUpdateEvent<'_>) {
    if event.kind != IMAGINARY {
        return;
    }
    let held = read(event.stack);
    let of = if held.colour.is_some() {
        "crayon"
    } else {
        "pencil"
    };
    event.models.push(of.into());
    if event.display == ItemDisplayContext::Gui {
        event.models.push(held.mode.name().into());
    }
}

pub fn register_item_tint_sources(event: &mut RegisterItemTintSourcesEvent<'_>) {
    event.sources.push(TINT.into());
}

pub fn item_tint_source(event: &mut ItemTintSourceEvent<'_>) {
    if event.source == TINT {
        let data = custom_data(event.stack).unwrap_or_default();
        event.color = 0xFF00_0000 | (colour(&data).unwrap_or(0) as u32 & 0x00FF_FFFF);
    }
}
