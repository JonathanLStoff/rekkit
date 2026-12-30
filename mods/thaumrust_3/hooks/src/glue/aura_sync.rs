//! Tells the players near an aura node about it (`AuraManager#sendNodePacket` and its two neighbours), and keeps
//! what the client was told.
//!
//! Node keys count per level, so everything here goes only to players in the node's own level, and the client drops
//! its nodes when it changes level. That is why the messages carry no dimension.

use super::{aura, net};
use mod_api::*;
use std::sync::{Mutex, PoisonError};
use tc::aura::exchange::{Transfer, Update};
use tc::aura::node::AuraNode;
use tc::client::nodes::{KnownNode, KnownNodes};
use tc::net::Message;

/// Players hear of the nodes around them at least once in this many ticks.
const RESEND_TICKS: i64 = 200;

/// The least distance, in blocks, at which a node is known.
const LEAST_RANGE: f64 = 32.0;

/// Sends what a tick of the host's level changed, and now and then the unchanged nodes too. Call it once a tick:
/// `update.changed` names a node once, so no player gets a node twice.
pub fn send(host: &mut dyn ServerHost, update: Update) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let now = level.game_time(&*host);
    let resend = now.is_some_and(|now| now.rem_euclid(RESEND_TICKS) == 0);
    let due = if resend {
        aura::all_keys(host)
    } else {
        update.changed
    };

    for key in update.deleted {
        // At any distance: a player who left the range still has the node.
        let gone = Message::AuraNodeGone { key };
        net::to_near(host, level, [0.0; 3], f64::INFINITY, &gone);
    }
    for key in due {
        if let Some(node) = aura::node(host, key) {
            net::to_near(host, level, node.pos, node_range(&node), &describe(&node));
        }
    }
    for transfer in update.transfers {
        let (middle, range) = transfer_reach(&transfer);
        let message = Message::AuraTransfer {
            from: transfer.from.map(|c| c as f32),
            to: transfer.to.map(|c| c as f32),
        };
        net::to_near(host, level, middle, range, &message);
    }
}

fn node_range(node: &AuraNode) -> f64 {
    node.influence().max(LEAST_RANGE)
}

/// The point halfway, and how far from it the transfer is seen.
fn transfer_reach(transfer: &Transfer) -> ([f64; 3], f64) {
    let Transfer { from, to } = transfer;
    let middle = std::array::from_fn(|i| (from[i] + to[i]) / 2.0);
    let squares = from.iter().zip(to).map(|(a, b)| (a - b).powi(2));
    (middle, squares.sum::<f64>().sqrt() + LEAST_RANGE)
}

fn describe(node: &AuraNode) -> Message {
    // A number too large for the message becomes the largest that fits. The original's went negative.
    let short = |value: i32| value.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
    Message::AuraNode {
        key: node.key,
        at: node.pos.map(|c| c as f32),
        level: short(node.level),
        base: short(node.base),
        flux: short(node.flux.iter().map(|(_, amount)| amount).sum()),
        locked: node.locked,
        kind: node.kind,
    }
}

static KNOWN: Mutex<Option<KnownNodes>> = Mutex::new(None);

/// Runs `f` on the nodes the client knows, with the number of the dimension it is in; None outside a world.
/// Nodes of a level the player has left are gone before `f` sees them.
pub fn with_known<R>(
    host: &dyn ClientHost,
    f: impl FnOnce(&mut KnownNodes, i32) -> R,
) -> Option<R> {
    // The host has a dimension only inside a world.
    let dimension = host
        .local_player()
        .map(|_| dimension_number(host.dimension()));
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    known.track_world(dimension);
    dimension.map(|dimension| f(known, dimension))
}

/// Drops the nodes of a world the player has left, also when no message comes.
pub fn client_tick(host: &dyn ClientHost) {
    with_known(host, |_, _| ());
}

/// A message about a node came in.
pub fn receive(host: &dyn ClientHost, message: &Message) {
    with_known(host, |known, dimension| apply(known, dimension, message));
}

fn apply(known: &mut KnownNodes, dimension: i32, message: &Message) {
    match *message {
        Message::AuraNode {
            key,
            at,
            level,
            base,
            flux,
            locked,
            kind,
        } => known.update(KnownNode {
            key: key.cast_signed(),
            pos: at,
            dimension,
            level,
            base_level: base,
            flux,
            locked,
            kind: kind.id(),
        }),
        Message::AuraNodeGone { key } => known.remove(key.cast_signed()),
        _ => {}
    }
}

/// The client's store numbers dimensions, as the original did; the engine names them. Other dimensions than the
/// original's three get a number made from their name (FNV-1a).
fn dimension_number(name: &str) -> i32 {
    match name {
        "minecraft:overworld" => 0,
        "minecraft:the_nether" => -1,
        "minecraft:the_end" => 1,
        _ => name
            .bytes()
            .fold(0x811c_9dc5_u32, |hash, byte| {
                (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
            })
            .cast_signed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::aspects::{aspect::Aspect, list::AspectList};
    use tc::aura::node::NodeType;

    fn node(level: i32, base: i32) -> AuraNode {
        AuraNode {
            key: 7,
            pos: [1.5, 64.5, -3.5],
            level,
            base,
            kind: NodeType::Dark,
            locked: true,
            flux: AspectList::default(),
        }
    }

    /// What the client makes of a message after its way through bytes.
    fn arrive(known: &mut KnownNodes, message: &Message) {
        let bytes = message.encode().unwrap();
        apply(known, 0, &Message::decode(&bytes).unwrap());
    }

    #[test]
    fn a_node_reaches_the_client_with_all_its_values() {
        let mut sent = node(40, 50);
        sent.flux.add(Aspect::Evil, 3);
        sent.flux.add(Aspect::Death, 4);
        let mut known = KnownNodes::new();
        arrive(&mut known, &describe(&sent));
        let expected = KnownNode {
            key: 7,
            pos: [1.5, 64.5, -3.5],
            dimension: 0,
            level: 40,
            base_level: 50,
            flux: 7,
            locked: true,
            kind: NodeType::Dark.id(),
        };
        assert_eq!(known.get(7), Some(&expected));
    }

    #[test]
    fn a_deleted_node_is_forgotten() {
        let mut known = KnownNodes::new();
        arrive(&mut known, &describe(&node(40, 50)));
        arrive(&mut known, &Message::AuraNodeGone { key: 8 });
        assert!(known.get(7).is_some());
        arrive(&mut known, &Message::AuraNodeGone { key: 7 });
        assert!(known.get(7).is_none());
    }

    #[test]
    fn a_level_too_large_for_the_message_is_cut_to_the_largest() {
        let Message::AuraNode { level, base, .. } = describe(&node(40_000, 32_767)) else {
            panic!("not a node");
        };
        assert_eq!((level, base), (i16::MAX, i16::MAX));
    }

    #[test]
    fn a_node_is_known_within_a_quarter_of_its_base_but_at_least_32_blocks() {
        assert_eq!(node_range(&node(0, 100)), 32.0);
        assert_eq!(node_range(&node(0, 128)), 32.0);
        assert_eq!(node_range(&node(0, 400)), 100.0);
    }

    #[test]
    fn a_transfer_is_seen_32_blocks_past_its_length_from_the_middle() {
        let transfer = Transfer {
            from: [0.0, 60.0, 0.0],
            to: [6.0, 60.0, 8.0],
        };
        assert_eq!(transfer_reach(&transfer), ([3.0, 60.0, 4.0], 42.0));
    }

    #[test]
    fn dimensions_have_their_own_numbers() {
        let names = [
            "minecraft:overworld",
            "minecraft:the_nether",
            "minecraft:the_end",
            "some_mod:moon",
            "some_mod:mars",
        ];
        let numbers = names.map(dimension_number);
        assert_eq!(numbers[..3], [0, -1, 1]);
        for (i, number) in numbers.iter().enumerate() {
            assert!(!numbers[..i].contains(number), "{}", names[i]);
        }
    }
}
