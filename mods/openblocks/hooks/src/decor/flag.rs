//! The flag in the world, in the hand and drawn. No block model draws it: it turns by ten degrees.

use mod_api::*;
use ox::decor::flag::{
    CLOTH, Click, Colour, Hold, LEAN, POLE, TURN, angle, clicked, holds, placed_angle,
};
use rekkit_hooks::game::Game;
use rekkit_hooks::model_box::ModelBox;

use super::trophy::TROPHY;
use crate::base::{carries, kind};

pub const FLAG: &str = "openblocks:flag";

const FACING: &str = "facing";
const ANGLE: &str = "angle";
const COLOUR: &str = "colorIndex";
/// The original's one fence is wooden; the nether brick one is another block.
const FENCES: &str = "minecraft:wooden_fences";

const POLE_SPRITE: &str = "openblocks:models/flagpole";
const CLOTH_SPRITE: &str = "openblocks:models/flag";
const WHITE: u32 = 0x00FF_FFFF;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(FLAG);
    r.item_part(item, Held);
    let air = r.block_key("minecraft:air");
    let entity = r.block_entity_type("flag").blocks(&["flag"]).build();
    if let Err(error) = r.block_entity_part(&entity, Flag { air }) {
        log::error!("{FLAG}: {error:?}");
    }
}

/// The green one, kind 0, is the plain item.
pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    if event.item == FLAG {
        kind::plain(event);
    }
}

/// A click on a flag or a trophy never uses the item in the air as well: the original's client takes
/// every such click for done, whatever the server makes of it.
pub fn right_click_item(host: &HostSide, event: &mut RightClickItemEvent<'_>) {
    let HostSide::Client(host) = host else {
        return;
    };
    let takes_it = |state: String| state.starts_with(FLAG) || state.starts_with(TROPHY);
    let taken = match host.crosshair_target() {
        Some(CrosshairTarget::Block { state, .. }) => {
            host.block_state_string(state).is_some_and(takes_it)
        }
        _ => false,
    };
    let sneaks = host
        .local_player()
        .and_then(|player| player.entity().is_shift_key_down(&**host));
    if taken && sneaks != Some(true) {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Consume;
    }
}

/// Who sneaks places none, nor does a click where no flag can stay: it goes on and changes the
/// colour.
pub fn use_item_on_block(host: &HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::ItemAfterBlock {
        return Flow::Continue;
    }
    let host: &dyn Host = match host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let held = event.click.stack.map(|stack| stack.item().id(host));
    let sneaks = || {
        let player = host.player(event.click.player)?;
        player.entity().is_shift_key_down(host)
    };
    if held.is_none_or(|held| held != FLAG) {
        return Flow::Continue;
    }
    if sneaks() != Some(true) && has_place(host, event.click) != Some(false) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Pass;
    Flow::Cancel
}

struct Flag {
    air: BlockKey,
}

/// Where the block a flag leans on is, and its side towards the flag.
fn behind(facing: &str) -> ([i32; 3], BlockFace) {
    match facing {
        "up" => ([0, -1, 0], BlockFace::Up),
        "north" => ([0, 0, 1], BlockFace::North),
        "south" => ([0, 0, -1], BlockFace::South),
        "west" => ([1, 0, 0], BlockFace::West),
        "east" => ([-1, 0, 0], BlockFace::East),
        _ => ([0, 1, 0], BlockFace::Down),
    }
}

/// Whether a flag stays where this click puts it.
fn has_place(host: &dyn Host, click: &BlockClick<'_>) -> Option<bool> {
    let level = host.player(click.player)?.level(host)?;
    let states = host.block_states();
    let free = |at| Some(states.replaceable(level.block_state(host, at)?) == Some(true));
    let step = click.hit.face;
    let beside = |at: [i32; 3], step: [i32; 3]| std::array::from_fn(|i| at[i] + step[i]);
    let mut at = click.pos;
    if !free(at)? {
        at = beside(at, step);
        if !free(at)? {
            return Some(false);
        }
    }
    let facing = match step {
        [0, 1, 0] => "up",
        [0, 0, -1] => "north",
        [0, 0, 1] => "south",
        [-1, 0, 0] => "west",
        [1, 0, 0] => "east",
        _ => return Some(false),
    };
    let (step, face) = behind(facing);
    let at = beside(at, step);
    if carries::carries_in(host, level, at, face) {
        return Some(holds(facing, Hold::Solid));
    }
    let state = level.block_state(host, at)?;
    let block = state.block();
    let tags = host.tags();
    let in_tags = tags.block_tags(block).unwrap_or_default();
    let fence = in_tags
        .into_iter()
        .filter_map(|tag| tags.name(tag))
        .any(|tag| tag.to_string() == FENCES);
    let on = if fence {
        Hold::Fence
    } else if block.id(host) == FLAG {
        Hold::Flag {
            standing: state.property(&states, FACING) == Ok(Some("up")),
        }
    } else {
        Hold::Nothing
    };
    Some(holds(facing, on))
}

fn stays(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, facing: &str) -> bool {
    let ([dx, dy, dz], face) = behind(facing);
    let at = [x + dx, y + dy, z + dz];
    let on = if carries::carries(level, at, face) {
        Hold::Solid
    } else {
        level.block_state(at).map_or(Hold::Nothing, |state| {
            if level.block_in_tag(state.block(), FENCES) == Some(true) {
                Hold::Fence
            } else if level.state_block(state) == Some(FLAG) {
                Hold::Flag {
                    standing: level.state_property(state, FACING) == Some("up"),
                }
            } else {
                Hold::Nothing
            }
        })
    };
    holds(facing, on)
}

#[mod_api::horizon_part]
impl BlockPart for Flag {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = match event.context.face {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
        };
        if !stays(level, event.context.pos, facing) {
            return Some(None);
        }
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let colour = event.stack.map_or(0, kind::of);
        let mut game = Game::at(host, event.level);
        let facing = game.native_block_property(event.pos, FACING);
        let angle = placed_angle(facing.as_deref().unwrap_or_default());
        game.native_with_mod_block_entity(event.pos, |entity| {
            write(&mut entity.nbt, angle, Colour::of(colour));
        });
        game.sync(event.pos);
    }

    /// Air: one that loses its hold drops.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let facing = level.state_property(event.state, FACING)?;
        if stays(level, event.pos, facing) {
            return None;
        }
        BlockState::of(&level.block_states(), self.air, &[]).ok()
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let facing = game.native_block_property(pos, FACING)?;
        match clicked(&facing, game.is_sneaking()) {
            Click::Spent => Some(InteractionResult::Success),
            Click::Turns => {
                game.native_with_mod_block_entity(pos, |entity| {
                    let (angle, colour) = read(&entity.nbt);
                    write(&mut entity.nbt, angle + TURN, colour);
                });
                game.sync(pos);
                // The hand moves, but a held item still gets the click.
                event
                    .click
                    .stack
                    .is_none()
                    .then_some(InteractionResult::Success)
            }
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Flag {
    fn block_entity(&self, side: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // A client draws nothing until the server's data says what it is.
        if matches!(side, LevelSide::Client(_)) {
            return Some(Compound::default());
        }
        let mut nbt = Compound::default();
        write(&mut nbt, 0.0, Colour::default());
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let (angle, colour) = read(&event.entity.nbt);
        let mut sent = Compound::default();
        write(&mut sent, angle, colour);
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if !event.entity.nbt.contains_key(&COLOUR.into()) {
            return;
        }
        let (angle, colour) = read(&event.entity.nbt);
        let state = host.block_state_string(event.state).unwrap_or_default();
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([0.5, 0.0, 0.5]);
        draw.rotate_about([0.0, 1.0, 0.0], -angle, [0.0; 3]);
        if !state.contains("facing=up") {
            let (lean, step) = LEAN;
            draw.rotate_about([1.0, 0.0, 0.0], lean, [0.0; 3]);
            draw.translate(step);
        }
        let (at, size, texture) = POLE;
        let pole = ModelBox {
            texture: [texture; 2],
            ..ModelBox::new(at, size, [0.0; 2])
        };
        for (corners, uv) in pole.quads() {
            draw.quad(POLE_SPRITE, corners, uv, WHITE);
        }
        for (corners, uv) in CLOTH {
            draw.quad(CLOTH_SPRITE, corners, uv, colour.rgb());
        }
        draw.pop();
    }

    /// The cloth hangs a whole block out, to whichever side.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-1.0, -1.0, -1.0, 2.0, 2.0, 2.0];
    }
}

fn read(data: &Compound) -> (f32, Colour) {
    let turned = match data.get(&ANGLE.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => 0.0,
    };
    let colour = match data.get(&COLOUR.into()) {
        Some(Tag::Byte(number)) => i32::from(*number),
        Some(Tag::Int(number)) => *number,
        _ => 0,
    };
    (angle(turned), Colour::of(colour as u32))
}

fn write(data: &mut Compound, angle: f32, colour: Colour) {
    data.insert(ANGLE.into(), Tag::Float(angle.to_bits()));
    data.insert(COLOUR.into(), Tag::Byte(colour.number() as i8));
}

struct Held;

#[mod_api::horizon_part]
impl ItemPart for Held {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let mut stack = event.stack.clone();
            let next = Colour::of(kind::of(&stack)).next();
            kind::set(&mut stack, next.number().into());
            let player = host.player(event.player)?.entity();
            let _ = host
                .living(player)?
                .set_hand_item(host, event.hand, Some(stack));
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}
