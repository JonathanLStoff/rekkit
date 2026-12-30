//! The warded jar (`TileJarFillable`): what others put in and take out, its drop, and that it takes a click.

use crate::glue::client::particles::below;
use mod_api::*;
use rekkit_hooks::{Game, machine};
use tc::aspects::aspect::Aspect;
use tc::warded_jar::{AMOUNT, ASPECT, BLOCK, FILLED, Jar, Wobbles};

/// The jars that wobble on this client.
pub static WOBBLES: Wobbles = Wobbles::new();

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let part = WardedJar {
        empty: r.item_key(BLOCK),
        filled: r.item_key(FILLED),
    };
    r.block_part(block, JarBlock);
    r.block_part(block, super::step_sound::JAR);
    let entity = r.block_entity_type("warded_jar");
    let entity = entity.blocks(&["warded_jar"]).build();
    if let Err(error) = r.block_entity_part(&entity, part) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// What the jar at `pos` holds; none if no warded jar stands there.
pub fn get(game: &mut Game, pos: [i32; 3]) -> Option<Jar> {
    edit(game, pos, |jar| *jar)
}

/// Puts an aspect in and returns the rest: all of it where no jar stands.
#[must_use = "the rest is still the caller's"]
pub fn add(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> i32 {
    edit(game, pos, |jar| jar.add(aspect, amount)).unwrap_or(amount)
}

/// Takes the whole amount, or nothing and answers false.
#[must_use = "nothing was taken if this is false"]
pub fn take(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |jar| jar.take(aspect, amount)).unwrap_or(false)
}

/// Replaces what is inside, for a command or a placed jar of essentia; false if no jar stands there.
pub fn set(game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
    edit(game, pos, |jar| *jar = Jar::holding(aspect, amount)).is_some()
}

/// Runs `f` on the jar at `pos`. A change is saved and sent to the clients.
fn edit<R>(game: &mut Game, pos: [i32; 3], f: impl FnOnce(&mut Jar) -> R) -> Option<R> {
    if game.native_block(pos) != BLOCK {
        return None;
    }
    let (out, changed) = game.native_with_mod_block_entity(pos, |entity| {
        let before: Jar = machine::load(&entity.nbt).unwrap_or_default();
        let mut jar = before;
        let out = f(&mut jar);
        if jar != before {
            machine::store(&mut entity.nbt, &jar);
        }
        (out, jar != before)
    })?;
    if changed {
        game.sync(pos);
    }
    Some(out)
}

/// `right_click_block`: the jar takes the click and does nothing else; only a brain's jar wobbles and rings at it
/// (`BlockJar#a:136-186`). The client must know, or it would show the block in hand as placed.
pub fn clicked(host: &mut HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> bool {
    let HostSide::Client(host) = host else {
        return false;
    };
    let click = event.click;
    let pos = click.pos;
    {
        let host: &dyn Host = &**host;
        let level = host.level(click.dimension.key().id());
        let block = level.and_then(|level| level.block(host, pos));
        if !block.is_some_and(|block| block.id(host) == BLOCK) || passes(host, click.player) {
            return false;
        }
    }
    *event.cancellation_result = InteractionResult::Success;
    true
}

/// A sneaking player with something in a hand uses that, not the block.
fn passes(host: &dyn Host, player: u128) -> bool {
    let sneaking = host
        .player(player)
        .filter(|player| player.is_secondary_use_active(host) == Some(true));
    let Some(living) = sneaking.and_then(|player| host.living(player.entity())) else {
        return false;
    };
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .any(|slot| living.equipment(host, slot).is_some())
}

/// The `minecraft:custom_data` of a jar of essentia. The amount is a number, which `bridge::set_custom_data`
/// would write as text.
fn item_data(aspect: Aspect, amount: i32) -> Compound {
    [
        (ASPECT.into(), Tag::String(aspect.key().into())),
        (AMOUNT.into(), Tag::Int(amount)),
    ]
    .into()
}

#[derive(Clone, Copy)]
struct WardedJar {
    empty: ItemKey,
    filled: ItemKey,
}

impl WardedJar {
    /// What a broken jar leaves.
    fn left(self, jar: Jar) -> Option<ItemStack> {
        let Some((aspect, amount)) = jar.contents() else {
            return ItemStack::new(self.empty, 1);
        };
        let mut stack = ItemStack::new(self.filled, 1)?;
        let data = Tag::Compound(item_data(aspect, amount));
        let patch = [("minecraft:custom_data".into(), data)].into();
        if let Err(error) = stack.set_components(patch) {
            log::error!("a broken warded jar lost {amount} {aspect:?}: {error:?}");
        }
        Some(stack)
    }
}

#[mod_api::horizon_part]
impl BlockPart for WardedJar {}

struct JarBlock;

#[mod_api::horizon_part]
impl BlockPart for JarBlock {
    /// `BlockJar#addBlockHitEffects`: a hit makes a jar that stands still wobble, and no crumbs fly.
    fn add_hit_effects(&self, _: &mut dyn ClientHost, event: &mut AddHitEffectsEvent<'_>) {
        *event.material = None;
        let BlockPos { x, y, z } = event.pos;
        WOBBLES.hit([x, y, z], event.face.normal(), below);
    }

    /// `BlockJar#addBlockDestroyEffects`: no crumbs fly when it breaks either.
    fn add_destroy_effects(&self, _: &mut dyn ClientHost, event: &mut AddDestroyEffectsEvent<'_>) {
        *event.material = None;
    }

    fn use_without_item(
        &self,
        _: &mut dyn ServerHost,
        _: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for WardedJar {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// The clients get all of it, for what draws the contents.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        _: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        WOBBLES.tick(event.pos);
    }

    /// Its loot table is empty: this drops the jar however it goes, in creative mode too, as the original.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let jar = machine::load(&event.entity.nbt).unwrap_or_default();
        event.drops.extend(self.left(jar));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_names_the_aspect_and_counts_in_a_number() {
        let data = item_data(Aspect::Fire, 40);
        assert_eq!(data.len(), 2);
        let aspect = data.get(&"aspect".into());
        assert_eq!(aspect, Some(&Tag::String("fire".into())));
        assert_eq!(data.get(&"amount".into()), Some(&Tag::Int(40)));
    }
}
