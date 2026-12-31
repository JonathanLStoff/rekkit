//! Circuit boards in the sockets of machines and farms.

use super::held;
use fo::circuits::{Board, Socket};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::bridge::custom_data_text;
use rekkit_hooks::{Game, component_text, game, machine};

/// Where a block entity keeps the board in its socket; the clients are sent it.
pub(super) const BOARD: &str = "board";
const IRON: &str = "forestry:soldering_iron";

pub fn register(_: &mut dyn Registrar) {}

pub(super) fn board(nbt: &Compound) -> Option<Board> {
    machine::get(nbt, BOARD)
}

/// The board an item is, if it is soldered.
pub(super) fn read(item: &Held) -> Option<Board> {
    let data = custom_data_text(item.extra.as_deref());
    Board::read(&item.item_id, |key| data.get(key).cloned())
}

pub(super) fn item(board: &Board) -> Held {
    let mut data = Compound::default();
    for (key, value) in board.data() {
        data.insert(key.as_str().into(), Tag::String(value.as_str().into()));
    }
    let mut all = Compound::default();
    all.insert("minecraft:custom_data".into(), Tag::Compound(data));
    let mut held = Held::new(&board.item, 1);
    held.extra = component_text::write(&all);
    held
}

/// `ContainerSocketedHelper`: a board on the cursor goes into the empty socket, a soldering iron
/// takes the one in it out.
pub(super) fn click(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>, socket: Socket) {
    let Some(mut game) = Game::new(host).map(|game| game.with_player(event.context.player, None))
    else {
        return;
    };
    let Some(mut carried) = event.carried.as_ref().map(|stack| held(&game, stack)) else {
        return;
    };
    match board(&event.entity.nbt) {
        None => {
            let Some(new) = read(&carried).filter(|board| board.layout.socket() == socket) else {
                return;
            };
            machine::put(&mut event.entity.nbt, BOARD, &new);
            carried.count -= 1;
        }
        Some(old) if carried.item_id == IRON => {
            game.give(&super::loose(&item(&old)));
            event.entity.nbt.remove(&BOARD.into());
            carried.damage += 1;
        }
        Some(_) => return,
    }
    let left = carried.count > 0 && (carried.item_id != IRON || carried.damage < IRON_USES);
    *event.carried = left.then(|| super::engine_stack(&game, &carried)).flatten();
    game.sync(event.context.pos);
}

const IRON_USES: u16 = 5;

/// The board that falls out of a broken block.
pub(super) fn fallen(nbt: &Compound) -> Option<ItemStack> {
    let stack = super::loose(&item(&board(nbt)?));
    game::build(game::known_key(&stack.item)?, &stack)
}

/// What a board in a socket says of itself (`ItemCircuitBoard.addInformation`).
pub(super) fn lines(board: &Board) -> impl Iterator<Item = String> {
    let circuits = board.circuits.into_iter().flatten();
    std::iter::once(format!("{}:", board.layout.name())).chain(circuits.flat_map(|circuit| {
        let more = circuit.tooltip().iter().map(|line| format!(" - {line}"));
        std::iter::once(circuit.name().to_string()).chain(more)
    }))
}

pub(super) fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    board: &Board,
    at: [f32; 2],
) {
    let key = Identifier::parse(&board.item)
        .ok()
        .and_then(|id| host.item_key(&id));
    let shown = key.and_then(|key| game::build(key, &super::loose(&item(board))));
    if let Some(shown) = shown {
        draw.item_stack(&shown, [origin[0] + at[0], origin[1] + at[1]], 16.0);
    }
}
