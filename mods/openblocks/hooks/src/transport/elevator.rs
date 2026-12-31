//! Both elevators in the world: their colour is a block state, which clients draw them by, set by
//! the stack they were placed from and by dyes. What sets the rotating one apart is in
//! `elevator_rotating`.

use std::sync::Arc;

use mod_api::*;
use ox::transport::elevator::{Colour, dyed};
use rekkit_hooks::game::Game;

use crate::base::kind;

pub const ELEVATOR: &str = "openblocks:elevator";
pub const ROTATING: &str = "openblocks:elevator_rotating";
const COLOR: &str = "color";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let elevator = r.block_key(ELEVATOR);
    r.block_part(elevator, Elevator);
}

pub fn register_block_tint_sources(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    event.sources.register(
        vec![TintLayer::Source(Arc::new(Tint))],
        vec![ELEVATOR.into(), ROTATING.into()],
    );
}

/// A plain elevator is the white one: without this it would not stack with one whose colour, 0, is
/// written down, nor make the rotating elevator.
pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    if [ELEVATOR, ROTATING].contains(&event.item) {
        kind::plain(event);
    }
}

struct Tint;

impl BlockTintSource for Tint {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        0xFF00_0000 | colour_of(*state, metadata).rgb()
    }

    fn relevant_properties(&self) -> Vec<String> {
        vec![COLOR.into()]
    }
}

struct Elevator;

#[mod_api::horizon_part]
impl BlockPart for Elevator {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(stack) = event.stack {
            let mut game = Game::at(host, event.level);
            recolour(&mut game, event.pos, Colour::of_kind(kind::of(stack)));
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let (mut game, colour) = clicked(host, event.click)?;
        recolour(&mut game, event.click.pos, colour);
        Some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        picked(host, event)
    }
}

pub fn colour_of(state: BlockState, metadata: &dyn BlockMetadata) -> Colour {
    let name = state.property(metadata, COLOR).ok().flatten();
    name.and_then(Colour::named).unwrap_or(Colour::WHITE)
}

/// Gives the elevator at `pos` a colour (`recolourBlock`). True when it had another.
pub fn recolour(game: &mut Game, pos: [i32; 3], colour: Colour) -> bool {
    let now = game.native_block_property(pos, COLOR);
    now.as_deref() != Some(colour.name())
        && game.native_set_block_property(pos, COLOR, colour.name())
}

/// The colours `item` gives as a dye.
pub fn colours(host: &dyn Host, item: ItemKey) -> Vec<Colour> {
    let tags = host.tags();
    let gives = |colour: &Colour| {
        let key = Identifier::parse(&colour.dyes()).ok();
        let key = key.and_then(|id| tags.key(&id));
        key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
    };
    Colour::all().filter(gives).collect()
}

/// The colour a click with a dye asks for; None for any other item. The dye is kept, as in the
/// original.
pub fn clicked<'a>(
    host: &'a mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<(Game<'a>, Colour)> {
    let colours = colours(&*host, click.stack?.item());
    let level = host.player(click.player)?.level(host)?;
    let colour = dyed(&colours, |count| {
        let bound = i32::try_from(count).unwrap_or(1);
        let drawn = level.with_random(host, |random| random.next_int_bound(bound));
        drawn
            .and_then(Result::ok)
            .and_then(|drawn| usize::try_from(drawn).ok())
            .unwrap_or(0)
    })?;
    Some((Game::at(host, level), colour))
}

/// The item of the picked elevator, with its colour.
pub fn picked(host: &dyn Host, event: &CloneItemStackEvent<'_>) -> Option<ItemStack> {
    let item = host.item_key(&Identifier::parse(event.block).ok()?)?;
    let mut stack = ItemStack::new(item, 1)?;
    let colour = colour_of(event.state, &host.block_states());
    kind::set(&mut stack, colour.kind());
    Some(stack)
}
