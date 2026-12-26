//! The rules of the personal blocks (`ic2/core/block/personal`: the safe, Trade-O-Mat and Energy-O-Mat)
//! and of the luminator (`TileEntityLuminator`), as numbers. No engine types: the glue in `hooks/`
//! reads the stacks and the net, asks these, and writes the result back.

/// The price of one offer (`euOffer`) when a block is new; the owner's buttons move it.
pub const PRICE: i32 = 1000;
/// `euBufferMax` of an Energy-O-Mat without storage upgrades, and its `maxOutputRate` without transformers.
const BUFFER: i32 = 10_000;
const OUTPUT: i32 = 32;
/// `getMaxEnergy` and `maxInput` of a luminator.
pub const LUMINATOR_CAPACITY: i32 = 10_000;
pub const LUMINATOR_MAX_IN: i32 = 32;

/// `canAccess`: the first player to use a block owns it; after that only the owner gets in.
pub fn claim(owner: &mut Option<u128>, player: u128) -> bool {
    match owner {
        None => {
            *owner = Some(player);
            true
        }
        Some(owner) => *owner == player,
    }
}

/// An item in a slot, as the trade rules see it.
#[derive(Clone, Copy, Debug)]
pub struct Pile<'a> {
    pub item: &'a str,
    pub count: u32,
    pub max: u32,
}

/// What a target inventory has room for, and what it holds to give.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Room {
    /// How many of the wanted item it can take.
    pub input: u32,
    /// How many of the offer it holds.
    pub stock: u32,
}

/// The room and stock of the slots of one target (`TileEntityTradeOMat#g`). An empty slot takes a
/// full stack of the wanted item.
pub fn room(slots: &[Option<Pile>], want: &str, want_max: u32, offer: &str) -> Room {
    let mut room = Room::default();
    for slot in slots {
        match slot {
            None => room.input += want_max,
            Some(pile) => {
                if pile.item == want {
                    room.input += pile.max.saturating_sub(pile.count);
                }
                if pile.item == offer {
                    room.stock += pile.count;
                }
            }
        }
    }
    room
}

/// What the output slot still takes of the offer: a full stack when it is empty.
pub fn output_room(output: Option<(u32, u32)>, offer_max: u32) -> u32 {
    output.map_or(offer_max, |(count, max)| max.saturating_sub(count))
}

/// `tradeCount`: the most whole trades that the input, the target's room and stock and the output allow.
pub fn trades(input: u32, want: u32, room: &Room, output_room: u32, offer: u32) -> u32 {
    if want == 0 || offer == 0 {
        return 0;
    }
    (input / want)
        .min(room.input / want)
        .min(output_room / offer)
        .min(room.stock / offer)
}

/// `attemptSet`: the price moves by `delta`, unless that would leave none.
pub fn price(offer: i32, delta: i32) -> i32 {
    match offer.saturating_add(delta) {
        moved if moved > 0 => moved,
        _ => offer,
    }
}

/// `demandsEnergy`: an Energy-O-Mat takes what is paid for, as far as its buffer has room.
pub fn demand(paid: i32, energy: i32, max: i32) -> i32 {
    paid.min(max - energy).max(0)
}

/// `euBufferMax`: 10000, and 10000 more for each energy storage upgrade.
pub fn buffer_max(storage: u32) -> i32 {
    BUFFER * (storage as i32 + 1)
}

/// `maxOutputRate`: 32, times 4 for each transformer upgrade, up to four of them.
pub fn output_rate(transformers: u32) -> i32 {
    OUTPUT * 4_i32.pow(transformers.min(4))
}

/// What a payment of `pay` items adds to `paidFor`: the price per item, divided before it is multiplied.
pub fn paid(price: i32, want: u32, pay: u32) -> i32 {
    price / want.max(1) as i32 * pay as i32
}

/// `TileEntityLuminator#g`: one EU burns every fourth game tick, and the lamp is lit while it holds some.
pub fn burn(energy: i32, game_time: i64) -> i32 {
    if game_time.rem_euclid(4) == 0 {
        (energy - 1).max(0)
    } else {
        energy
    }
}
