//! The luggage as an item (`ItemLuggage`): a use puts the mob down, a sneak click on the mob makes
//! the item again. Contents, name and everything else on the stack go both ways.

use mod_api::*;

use super::mob::{Contents, KIND, edit, read};

pub const LUGGAGE: &str = "openblocks:luggage";
const DATA: &str = "minecraft:custom_data";
const NAME: &str = "minecraft:custom_name";
/// How far ahead of the player it stands.
const AHEAD: f64 = 2.0;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let key = r.item_key(LUGGAGE);
    r.item_part(key, Luggage);
}

struct Luggage;

#[mod_api::horizon_part]
impl ItemPart for Luggage {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            put_down(host, event.player, event.hand);
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }
}

fn put_down(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
    let player = host.player(uuid)?;
    let entity = player.entity();
    let living = host.living(entity)?;
    let stack = living.hand_item(&*host, hand)?;
    if stack.item().id(&*host) != LUGGAGE {
        return None;
    }
    let level = player.level(&*host)?;
    let [x, y, z] = entity.position(&*host)?;
    let look = entity.view_vector(&*host)?;
    let at = [x + look[0] * AHEAD + 0.5, y, z + look[2] * AHEAD + 0.5];
    let creative = player.is_creative(&*host) == Some(true);
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let resource = ItemResource::of(&stack);
    let (contents, name) = unpack(&stack);
    let mut data = Compound::new();
    data.insert("Owner".into(), Tag::IntArray(ints(uuid).to_vec()));
    if let Some(name) = name {
        data.insert("CustomName".into(), name);
    }
    // Both or neither: the mob stands there, and the stack is one less.
    let done = host.transaction(|host, tx| {
        if !creative && place.extract(host, tx, &resource, 1) != 1 {
            return Err("the stack is gone");
        }
        let id = host.summon(level.dimension_id(), KIND, at, data);
        let mob = id.and_then(|id| host.entity(id)).ok_or("no mob")?;
        match edit(host, mob, |now| *now = contents) {
            Some(()) => Ok(()),
            None => {
                mob.discard(host);
                Err("its contents could not be set")
            }
        }
    });
    if let Err(why) = done {
        log::warn!("{LUGGAGE} was not put down: {why}");
    }
    None
}

/// A UUID as the game saves one.
pub fn ints(uuid: u128) -> [i32; 4] {
    [96, 64, 32, 0].map(|shift| (uuid >> shift) as u32 as i32)
}

/// What a stack carries, and its own name.
pub fn unpack(stack: &ItemStack) -> (Contents, Option<Tag>) {
    let mut rest = stack
        .components()
        .map(|patch| patch.as_nbt().clone())
        .unwrap_or_default();
    let name = rest.remove(&NAME.into());
    let data = match rest.remove(&DATA.into()) {
        Some(Tag::Compound(data)) => data,
        _ => Compound::new(),
    };
    (Contents::from_stack(data, rest), name)
}

/// How many slots a stack's luggage has more than the normal one's: any makes it look special.
pub fn is_special(stack: &ItemStack) -> bool {
    unpack(stack).0.special
}

/// The luggage `mob` as an item, which always carries data, as in the original.
pub fn pack(host: &mut dyn ServerHost, mob: EntityRef) -> Option<ItemStack> {
    let contents = read(host, mob)?;
    let name = mob.nbt(host)?.remove(&"CustomName".into());
    let key = host.item_key(&Identifier::parse(LUGGAGE).ok()?)?;
    let (data, mut patch) = contents.to_stack();
    patch.insert(DATA.into(), Tag::Compound(data));
    if let Some(name) = name {
        patch.insert(NAME.into(), name);
    }
    let mut stack = ItemStack::of(key);
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("{KIND} cannot become an item: {error:?}");
        return None;
    }
    Some(stack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_is_four_ints() {
        let uuid = 0x0000_0001_ffff_ffff_0000_0002_8000_0000;
        assert_eq!(ints(uuid), [1, -1, 2, i32::MIN]);
    }
}
