//! Glue for the rules on owned things: a warded block destroys the ender pearls that appear near it
//! (`EventHandler#entitySpawns`), and an iron guardian serves nobody but its owner
//! (`EventHandler#playerInteract`).

use crate::glue::entities::golems::body;
use mod_api::text::TextStyle;
use mod_api::*;
use tc::golems::state::GolemKind;
use tc::warding::Kind;

const PEARL: &str = "minecraft:ender_pearl";
/// Blocks each way of the pearl's own: a cube, not a ball.
const REACH: i32 = 5;
const DESTROYED: &str = "The magic of a nearby warded object destroys the ender pearl.";
const NOT_MASTER: &str = "You are not my Master!";

/// `entity_join_level`: true to keep the pearl out of the level. Its thrower is told.
pub fn destroys_pearl(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) -> bool {
    if event.kind != PEARL {
        return false;
    }
    let Some(pearl) = host.entity(event.entity) else {
        return false;
    };
    let Some(level) = pearl.level(&*host) else {
        return false;
    };
    let warded = around(event.pos).any(|pos| {
        let block = level.block(&*host, pos);
        block.is_some_and(|block| Kind::of(&block.id(&*host)).is_some())
    });
    if !warded {
        return false;
    }
    let thrower = host.projectile(pearl).and_then(|shot| shot.owner(&*host));
    let thrower = thrower.and_then(|thrower| host.living(thrower));
    if let Some(player) = thrower.and_then(|living| living.player(&*host)) {
        tell(host, player, destroyed());
    }
    true
}

/// The blocks whose wards reach what appears at `at`.
fn around(at: [f64; 3]) -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = at.map(|n| n.floor() as i32);
    let reach = || -REACH..=REACH;
    reach().flat_map(move |dx| {
        reach().flat_map(move |dy| reach().map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

fn destroyed() -> Text {
    let mut style = TextStyle::default();
    style.color = Some("dark_purple".into());
    style.italic = Some(true);
    Text::literal(DESTROYED).with_style(style)
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: Text) {
    if let Err(error) = player.tell(host, message) {
        log::error!("a message about an owned thing was not sent: {error:?}");
    }
}

/// `entity_interact`, before the golem's own answer: a guardian refuses a stranger, whatever is in the hand.
/// The client does not know the owner; there the golem's own answer already keeps the item from being used.
pub fn refuses(
    host: &mut HostSide<'_>,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if body::kind_of(event.kind) != Some(GolemKind::IronGuardian) {
        return None;
    }
    let HostSide::Server(host) = host else {
        return None;
    };
    let player = host.acting_player()?;
    let guardian = host.entity(event.entity.cast_unsigned())?;
    // Its saved key, not its state: that may be a tick behind a command.
    let keys = guardian.nbt(&mut **host)?;
    let owner = keys.get(&"Owner".into())?;
    let name = player.entity().name(&**host).unwrap_or_default();
    if !is_strangers(owner, &name, player.uuid()) {
        return None;
    }
    // Once a click, should both hands ask.
    if event.hand == Hand::Main {
        tell(&mut **host, player, Text::literal(NOT_MASTER));
    }
    Some(InteractionResult::Success)
}

/// Whether the guardian with this `Owner` has a master who is not this player. The original keeps the name;
/// a UUID, as the game's own pets have it, can come from a command.
fn is_strangers(owner: &Tag, name: &str, uuid: u128) -> bool {
    match owner {
        Tag::String(owner) => {
            let owner = String::from_utf16_lossy(&owner.0);
            !owner.is_empty() && owner != name
        }
        Tag::IntArray(ints) if ints.len() == 4 => {
            let id = ints
                .iter()
                .fold(0, |id, &n| id << 32 | u128::from(n.cast_unsigned()));
            id != uuid
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reach_is_a_cube_around_the_pearls_block() {
        // Below zero too, where a cut toward zero would be one block off.
        let near: Vec<_> = around([-0.5, 64.9, 7.0]).collect();
        assert_eq!(near.len(), 11 * 11 * 11);
        for corner in [[-6, 59, 2], [4, 69, 12], [-6, 69, 2], [-1, 64, 7]] {
            assert!(near.contains(&corner), "{corner:?}");
        }
        for outside in [
            [-7, 64, 7],
            [5, 64, 7],
            [-1, 58, 7],
            [-1, 70, 7],
            [-1, 64, 13],
        ] {
            assert!(!near.contains(&outside), "{outside:?}");
        }
    }

    #[test]
    fn all_warded_blocks_count_and_others_do_not() {
        for name in tc::warding::BLOCKS {
            assert!(Kind::of(&format!("thaumrust_3:{name}")).is_some(), "{name}");
        }
        for other in [
            "minecraft:stone",
            "minecraft:iron_door",
            "thaumrust_3:nitor",
        ] {
            assert!(Kind::of(other).is_none(), "{other}");
        }
    }

    #[test]
    fn the_pearls_message_is_dark_purple_and_italic() {
        let mut style = TextStyle::default();
        style.color = Some("dark_purple".into());
        style.italic = Some(true);
        let text = "The magic of a nearby warded object destroys the ender pearl.";
        assert_eq!(destroyed(), Text::literal(text).with_style(style));
    }

    #[test]
    fn a_guardian_refuses_everyone_but_its_owner() {
        let named = |name: &str| Tag::String(name.into());
        assert!(!is_strangers(&named("Azanor"), "Azanor", 1));
        assert!(is_strangers(&named("Azanor"), "Steve", 2));
        // Nobody's, as from /summon.
        assert!(!is_strangers(&named(""), "Steve", 2));
        let id = 0x8000_0001_0000_0002_ffff_ffff_0000_0004;
        let ints = Tag::IntArray(vec![i32::MIN + 1, 2, -1, 4]);
        assert!(!is_strangers(&ints, "Steve", id));
        assert!(is_strangers(&ints, "Steve", 1));
    }
}
