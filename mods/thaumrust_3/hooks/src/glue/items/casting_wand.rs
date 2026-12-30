//! Glue for the casting wand: its vis charges in the inventory and shows in the tooltip, and it makes a crucible,
//! a Thaumonomicon, an infernal furnace or a running node magnet of what it is used on. It also crafts from a
//! crucible, empties alembics and turns golems back into their items.
//!
//! `arcane_worktable`, `infusion_altar_structure`, `arcane_bore`, `arcane_bore_base` and `warding` have their own
//! parts on the wands for their blocks.
//!
//! Whatever a wand pays for calls [`spend`] with the full price: the worn discount and the creative
//! rule are applied here. [`has_charge`] only asks.

use crate::glue::blocks::{alembic, crucible, crystal_core};
use crate::glue::client::particle_block;
use crate::glue::entities::golems::body;
use crate::glue::entities::special_items;
use crate::glue::items::use_items::placer_data;
use crate::glue::tooltip::GREY;
use crate::glue::{aura, crucible_wand, net_effects, research};
use mod_api::*;
use rekkit_hooks::{Game, bridge, machine};
use std::collections::HashMap;
use tc::alembic::{Alembic, BLOCK as ALEMBIC};
use tc::aspects::aspect::Aspect;
use tc::crucible::{BLOCK as CRUCIBLE, Crucible};
use tc::golems::state::{Accessories, Core, GolemKind};
use tc::items::wand_structures::{
    BOOK, BOOK_SPARKLE, Cell, FURNACE_SPARKLE, Make, cubes, furnace_front, furnace_parts,
    magnet_core,
};
use tc::items::wand_vis::{self, CastingWand, Charge, Payment};

/// The slots a wand charges in: the main inventory and, new since the original, the off hand.
const MAIN_SLOTS: std::ops::Range<i32> = 0..36;
const OFF_HAND: i32 = -106;
/// The colour of the sparkles on a new crucible.
const CRUCIBLE_SPARKLE: i8 = 1;

/// An alembic poured out or spilled.
const POUR_SOUND: &str = "thaumrust_3:bubble";
const POUR_VOLUME: f32 = 0.2;
/// A golem that becomes its item.
const GOLEM_SOUND: &str = "thaumrust_3:zap";
const GOLEM_VOLUME: f32 = 0.5;
/// How far above the golem's feet its item appears: 0.5 to the item's middle, which is 0.125 above its bottom.
const PLACER_HEIGHT: f64 = 0.375;
const PLACER_DELAY: u32 = 10;

pub fn register(r: &mut dyn Registrar) {
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, Vis(wand));
        let item = r.item_key(wand.id());
        r.item_part(item, Build);
        let item = r.item_key(wand.id());
        r.item_part(item, Service);
    }
}

/// The vis on a wand; None if it never had any.
pub fn vis(stack: &ItemStack) -> Option<i32> {
    bridge::custom_data(stack).get(wand_vis::VIS)?.parse().ok()
}

/// Writes the vis of the wand at `place`; false if it is not there any more.
pub fn set_vis(host: &mut dyn ServerHost, place: &ItemPlace, vis: i32) -> bool {
    let entry = HashMap::from([(wand_vis::VIS.to_string(), vis.to_string())]);
    let done = host.transaction(|host, tx| {
        let edited = place.edit(host, tx, |stack| {
            bridge::set_custom_data(stack, &entry, None)
        });
        if edited { Ok(()) } else { Err(()) }
    });
    done.is_ok()
}

/// What `amount` vis cost this player, with what they wear (`getTotalVisDiscount`).
pub fn cost(host: &dyn Host, player: PlayerRef, amount: i32) -> i32 {
    use EquipmentSlot::{Chest, Feet, Head, Legs};
    let discount = host.living(player.entity()).map_or(0, |living| {
        [Feet, Legs, Chest, Head]
            .into_iter()
            .filter_map(|slot| living.equipment(host, slot))
            .map(|worn| wand_vis::discount_of(&worn.item().id(host)))
            .sum()
    });
    wand_vis::cost(amount, discount)
}

/// Whether the wand can pay `amount` for this player (`hasCharge`).
pub fn has_charge(host: &dyn Host, player: PlayerRef, wand: &ItemStack, amount: i32) -> bool {
    let cost = cost(host, player, amount);
    matches!(wand_vis::pay(vis(wand), cost, false), Payment::Paid(_))
}

/// Pays `amount` from the wand at `place`, with the wand's sound; or tells the player that it holds too little.
/// False if it was not paid: then do nothing.
pub fn spend(host: &mut dyn ServerHost, player: PlayerRef, place: &ItemPlace, amount: i32) -> bool {
    match take(host, player, place, amount) {
        Payment::Paid(_) => {
            if let Some(at) = player.entity().position(host)
                && let Some(level) = host.level(host.dimension())
            {
                let (sound, volume) = (wand_vis::SOUND, wand_vis::SOUND_VOLUME);
                level.play_sound(host, sound, at, SoundSource::Players, volume, 1.0);
            }
            true
        }
        Payment::Refused { tell } => {
            if tell && let Err(error) = player.tell(host, Text::literal(wand_vis::TOO_LITTLE)) {
                log::error!("a wand's refusal was not told: {error:?}");
            }
            false
        }
    }
}

fn take(host: &mut dyn ServerHost, player: PlayerRef, place: &ItemPlace, amount: i32) -> Payment {
    const GONE: Payment = Payment::Refused { tell: false };
    let Some(wand) = place.stack(host) else {
        return GONE;
    };
    let before = vis(&wand);
    let creative = player.is_creative(host) == Some(true);
    let payment = wand_vis::pay(before, cost(host, player, amount), creative);
    match payment {
        Payment::Paid(left) if before != Some(left) && !set_vis(host, place, left) => GONE,
        payment => payment,
    }
}

struct Vis(CastingWand);

#[mod_api::horizon_part]
impl ItemPart for Vis {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !MAIN_SLOTS.contains(&event.slot) && event.slot != OFF_HAND {
            return;
        }
        let Some(player) = host.acting_player() else {
            return;
        };
        let Some(age) = player.entity().tick_count(host) else {
            return;
        };
        let new = match self.0.charge(vis(event.stack), age) {
            Charge::Nothing => return,
            Charge::Fill(vis) => vis,
            Charge::Draw(vis) => {
                let Some(at) = player.entity().position(host) else {
                    return;
                };
                if !aura::draw_vis(host, at, 1, true) {
                    return;
                }
                vis
            }
        };
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        set_vis(host, &place, new);
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(line) = wand_vis::tooltip(vis(event.stack)) {
            event.lines.push((Text::literal(line), GREY));
        }
    }

    /// A wand that only charged stays up in the hand.
    fn should_cause_reequip_animation(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        let same = event
            .old
            .is_some_and(|old| old.item() == event.stack.item());
        if same && !event.slot_changed {
            event.reequip = false;
        }
    }
}

/// What stands at `pos`, for the shapes.
fn cell(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Cell {
    level.block(host, pos).map_or(Cell::Other, |block| {
        Cell::of(&block.id(host), || {
            level.block_property(host, pos, "level").as_deref() == Some("0")
        })
    })
}

/// A wand used on a block.
struct Site {
    level: LevelRef,
    pos: [i32; 3],
    player: PlayerRef,
    wand: ItemPlace,
}

/// Each `make_` checks that it can be done, then pays, then does it; None if nothing was made.
impl Site {
    fn pay(&self, host: &mut dyn ServerHost, make: Make) -> bool {
        spend(host, self.player, &self.wand, make.vis())
    }

    fn set(
        &self,
        host: &mut dyn ServerHost,
        pos: [i32; 3],
        state: BlockState,
        flags: BlockUpdateFlags,
    ) -> bool {
        match self.level.set_block(host, pos, state, flags) {
            Ok(done) => done,
            Err(error) => {
                log::error!("a wand did not change the block at {pos:?}: {error:?}");
                false
            }
        }
    }

    /// `WandManager#createCrucible`.
    fn make_crucible(&self, host: &mut dyn ServerHost) -> Option<()> {
        let state = host.block_state_id(tc::crucible::BLOCK)?;
        if !self.pay(host, Make::Crucible) {
            return None;
        }
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if !self.set(host, self.pos, state, flags) {
            return None;
        }
        net_effects::block_sparkle(
            host,
            self.player.entity(),
            self.pos,
            CRUCIBLE_SPARKLE,
            net_effects::SPARKLES,
        );
        Some(())
    }

    /// `WandManager#createThaumonomicon`.
    fn make_book(&self, host: &mut dyn ServerHost) -> Option<()> {
        let air = host.block_state_id("minecraft:air")?;
        let book = ItemStack::new(host.item_key(&Identifier::parse(BOOK).ok()?)?, 1)?;
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if !self.pay(host, Make::Book) || !self.set(host, self.pos, air, flags) {
            return None;
        }
        let [x, y, z] = self.pos.map(f64::from);
        let at = [x + 0.5, y + 0.3, z + 0.5];
        if special_items::spawn_still_magic_item(host, self.level, at, &book).is_none() {
            log::error!("the Thaumonomicon at {at:?} was not made");
        }
        net_effects::block_sparkle(
            host,
            self.player.entity(),
            self.pos,
            BOOK_SPARKLE,
            net_effects::SPARKLES,
        );
        Some(())
    }

    /// `WandManager#createArcaneFurnace`.
    fn make_furnace(&self, host: &mut dyn ServerHost) -> Option<()> {
        for first in cubes(self.pos) {
            let Some(front) = furnace_front(first, |pos| cell(&*host, self.level, pos)) else {
                continue;
            };
            let mut parts = Vec::new();
            for (pos, state) in furnace_parts(first, front) {
                parts.push((pos, host.block_state_id(&state)?));
            }
            if !self.pay(host, Make::Furnace) {
                continue;
            }
            // Without telling the neighbours: a part must not hear of a change before all of them stand.
            for &(pos, state) in &parts {
                self.set(host, pos, state, BlockUpdateFlags::CLIENTS);
            }
            for (pos, _) in parts {
                net_effects::block_sparkle(
                    host,
                    self.player.entity(),
                    pos,
                    FURNACE_SPARKLE,
                    net_effects::SPARKLES,
                );
            }
            return Some(());
        }
        None
    }

    /// `WandManager#createNodeMagnet`.
    fn make_magnet(&self, host: &mut dyn ServerHost) -> Option<()> {
        for first in cubes(self.pos) {
            let Some(at) = magnet_core(first, |pos| cell(&*host, self.level, pos)) else {
                continue;
            };
            let core = crystal_core::get(&mut Game::new(host)?, at);
            if core.is_some_and(|core| !core.active) && self.pay(host, Make::Magnet) {
                return crystal_core::activate(&mut Game::new(host)?, at).then_some(());
            }
        }
        None
    }
}

/// The structures of `ItemWandCasting#onItemUseFirst:209-223`.
struct Build;

#[mod_api::horizon_part]
impl ItemPart for Build {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(click.dimension.key().id())?;
        let make = Make::of(&level.block(host, click.pos)?.id(host))?;
        if let Some(key) = make.research()
            && !research::is_complete(host, click.player, key)
        {
            return None;
        }
        let site = Site {
            level,
            pos: click.pos,
            player: host.player(click.player)?,
            wand: ItemPlace::PlayerHand {
                player: click.player,
                hand: click.hand,
            },
        };
        let made = match make {
            Make::Book => site.make_book(host),
            Make::Crucible => site.make_crucible(host),
            Make::Furnace => site.make_furnace(host),
            Make::Magnet => site.make_magnet(host),
        };
        made.map(|()| InteractionResult::SuccessServer)
    }

    /// Ends the click on the client too, where the wand can make something, so that the off hand is not used after
    /// it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let level = host.level(host.dimension())?;
        let make = Make::of(&level.block(&*host, event.pos)?.id(&*host))?;
        if let Some(key) = make.research()
            && !research::client_is_complete(host, key)
        {
            return None;
        }
        let look = |pos| cell(&*host, level, pos);
        let stands = match make {
            Make::Book | Make::Crucible => true,
            Make::Furnace => cubes(event.pos).any(|first| furnace_front(first, look).is_some()),
            Make::Magnet => cubes(event.pos).any(|first| magnet_core(first, look).is_some()),
        };
        let player = host.player(event.player)?;
        (stands && has_charge(&*host, player, event.stack, make.vis()))
            .then_some(InteractionResult::Success)
    }
}

/// What a wand does to a crucible or an alembic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Craft,
    SpillCrucible,
    /// Into the crucible behind it.
    Pour,
    SpillAlembic,
}

/// `ItemWandCasting#onItemUseFirst:247-264`: nothing unless it boils with aspects in it.
fn crucible_work(crucible: &Crucible, sneaking: bool) -> Option<Work> {
    let ready = crucible.is_boiling() && !crucible.aspects().is_empty();
    ready.then_some(if sneaking {
        Work::SpillCrucible
    } else {
        Work::Craft
    })
}

/// `ItemWandCasting#onItemUseFirst:229-245`: an empty one is still spilled, with its sound. `boiling` is asked of
/// the crucible behind the alembic.
fn alembic_work(alembic: &Alembic, sneaking: bool, boiling: impl FnOnce() -> bool) -> Option<Work> {
    if sneaking {
        return Some(Work::SpillAlembic);
    }
    (alembic.contents().is_some() && boiling()).then_some(Work::Pour)
}

/// The place an alembic with this `facing` property is turned to: its crucible's.
fn behind([x, y, z]: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    Some(match facing {
        "north" => [x, y, z - 1],
        "south" => [x, y, z + 1],
        "west" => [x - 1, y, z],
        "east" => [x + 1, y, z],
        _ => return None,
    })
}

/// The sound's pitch for a random number from 0 to 1.
fn pour_pitch(roll: f32) -> f32 {
    1.0 + roll * 0.4
}

/// The saved data at `pos`; the clients have all of a crucible's and an alembic's.
fn data(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Compound {
    let entity = host.block_entity(level, pos);
    entity
        .and_then(|entity| entity.data(host))
        .unwrap_or_default()
}

/// The place behind the alembic at `pos`.
fn alembics_crucible(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    behind(pos, &level.block_property(host, pos, "facing")?)
}

/// What the wand does to the block at `pos`; None for every other block too. Changes nothing.
fn work(host: &dyn Host, level: LevelRef, pos: [i32; 3], sneaking: bool) -> Option<Work> {
    let block = |pos| level.block(host, pos).map(|block| block.id(host));
    let crucible_at = |pos| machine::load::<Crucible>(&data(host, level, pos)).unwrap_or_default();
    match block(pos)?.as_str() {
        CRUCIBLE => crucible_work(&crucible_at(pos), sneaking),
        ALEMBIC => {
            let held: Alembic = machine::load(&data(host, level, pos)).unwrap_or_default();
            alembic_work(&held, sneaking, || {
                alembics_crucible(host, level, pos).is_some_and(|at| {
                    block(at).as_deref() == Some(CRUCIBLE) && crucible_at(at).is_boiling()
                })
            })
        }
        _ => None,
    }
}

/// Empties the alembic at `pos` and returns what was in it.
fn empty(game: &mut Game, pos: [i32; 3]) -> Option<(Aspect, i32)> {
    let (aspect, amount) = alembic::get(game, pos)?.contents()?;
    alembic::take(game, pos, aspect, amount).then_some((aspect, amount))
}

fn pour_sound(game: &mut Game, pos: [i32; 3]) {
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_float());
    let at = pos.map(|at| f64::from(at) + 0.5);
    game.play_sound(POUR_SOUND, at, POUR_VOLUME, pour_pitch(roll.unwrap_or(0.5)));
}

/// The item of a golem, with its core and accessories and nothing else of it.
fn placer(
    host: &dyn Host,
    kind: GolemKind,
    core: Core,
    accessories: &Accessories,
) -> Option<ItemStack> {
    let id = Identifier::parse(&format!("thaumrust_3:{}", kind.placer_name())).ok()?;
    let mut stack = ItemStack::new(host.item_key(&id)?, 1)?;
    if let Some(data) = placer_data(core, accessories) {
        let patch = [("minecraft:custom_data".into(), Tag::Compound(data))].into();
        if let Err(error) = stack.set_components(patch) {
            log::error!("a golem's item lost its core and accessories: {error:?}");
            return None;
        }
    }
    Some(stack)
}

/// `ItemWandCasting#a`: anyone's golem, for no vis; what it holds and carries falls beside its item. It stays if
/// its item cannot be made.
fn take_golem(host: &mut dyn ServerHost, golem: EntityRef, kind: GolemKind) -> Option<()> {
    if golem.is_alive(host) != Some(true) {
        return None;
    }
    let state = body::current(host, golem, kind)?;
    let stack = placer(&*host, state.kind, state.core, &state.accessories)?;
    let level = golem.level(host)?;
    let at = golem.position(host)?;
    let [x, y, z] = at;
    match level.spawn_item(host, x, y + PLACER_HEIGHT, z, stack, PLACER_DELAY) {
        Ok(Some(_)) => {}
        other => {
            log::error!("a golem's item was not dropped: {other:?}");
            return None;
        }
    }
    let source = SoundSource::Neutral;
    level.play_sound(host, GOLEM_SOUND, at, source, GOLEM_VOLUME, 1.0);
    for (height, stack) in body::unload(host, golem, kind) {
        match level.spawn_item(host, x, y + height, z, stack, PLACER_DELAY) {
            Ok(Some(_)) => {}
            other => log::error!("a golem's load was not dropped: {other:?}"),
        }
    }
    golem.discard(host);
    Some(())
}

/// The wand on crucibles, alembics and golems.
struct Service;

#[mod_api::horizon_part]
impl ItemPart for Service {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let pos = click.pos;
        let level = host.level(click.dimension.key().id())?;
        let player = host.player(click.player)?;
        let sneaking = player.is_secondary_use_active(host) == Some(true);
        match work(&*host, level, pos, sneaking)? {
            Work::Craft => {
                let vis = crucible_wand::vis_cost(&mut Game::at(host, level), pos)?;
                let wand = ItemPlace::PlayerHand {
                    player: click.player,
                    hand: click.hand,
                };
                if !spend(host, player, &wand, i32::try_from(vis).ok()?) {
                    return None;
                }
                crucible_wand::perform(&mut Game::at(host, level), pos, player);
            }
            Work::SpillCrucible => {
                crucible::spill(&mut Game::at(host, level), pos, None);
            }
            Work::Pour => {
                let to = alembics_crucible(&*host, level, pos)?;
                let mut game = Game::at(host, level);
                let (aspect, amount) = empty(&mut game, pos)?;
                crucible::add(&mut game, to, aspect, amount);
                pour_sound(&mut game, pos);
            }
            Work::SpillAlembic => {
                let mut game = Game::at(host, level);
                if let Some(held) = empty(&mut game, pos) {
                    let centre = pos.map(|at| f64::from(at) + 0.5);
                    aura::spill_flux(game.host, centre, &[held].into_iter().collect());
                }
                pour_sound(&mut game, pos);
            }
        }
        Some(InteractionResult::SuccessServer)
    }

    /// Ends the click on the client where the wand does something, so that the off hand is not used after it. What
    /// a craft costs only the server knows. The bubbles of a spilled alembic are only for the one who spills it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let level = host.level(host.dimension())?;
        let player = host.player(event.player)?;
        let sneaking = player.is_secondary_use_active(&*host) == Some(true);
        let work = work(&*host, level, event.pos, sneaking)?;
        if work == Work::SpillAlembic {
            let held: Alembic = machine::load(&data(&*host, level, event.pos)).unwrap_or_default();
            if let Some((aspect, _)) = held.contents() {
                particle_block::alembic_spill(host, event.pos, aspect.color());
            }
        }
        Some(InteractionResult::Success)
    }

    /// The golem's own click lets a casting wand through.
    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let kind = body::kind_of(event.kind)?;
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let golem = event.entity_ref(&*host)?;
        take_golem(host, golem, kind).map(|()| InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crucible_that_is_cold_or_empty_is_left_alone() {
        let mut cold = Crucible::default();
        assert_eq!(crucible_work(&cold, false), None);
        cold.add(Aspect::Metal, 8);
        assert_eq!(crucible_work(&cold, false), None);
        assert_eq!(crucible_work(&cold, true), None);
    }

    #[test]
    fn a_boiling_crucible_crafts_or_spills_when_sneaking() {
        let text = r#"{"heat":151,"full":true,"water_mb":1000}"#;
        let mut hot: Crucible = serde_json::from_str(text).unwrap();
        assert!(hot.is_boiling());
        assert_eq!(crucible_work(&hot, false), None);
        hot.add(Aspect::Metal, 8);
        assert_eq!(crucible_work(&hot, false), Some(Work::Craft));
        assert_eq!(crucible_work(&hot, true), Some(Work::SpillCrucible));
    }

    #[test]
    fn an_alembic_pours_only_into_a_boiling_crucible() {
        let nine = Alembic::holding(Aspect::Fire, 9);
        assert_eq!(alembic_work(&nine, false, || true), Some(Work::Pour));
        assert_eq!(alembic_work(&nine, false, || false), None);
        assert_eq!(alembic_work(&Alembic::default(), false, || true), None);
    }

    #[test]
    fn a_sneaking_player_spills_an_alembic_whatever_is_behind_it() {
        let unasked = || panic!("the crucible does not matter");
        let nine = Alembic::holding(Aspect::Fire, 9);
        assert_eq!(alembic_work(&nine, true, unasked), Some(Work::SpillAlembic));
        let none = Alembic::default();
        assert_eq!(alembic_work(&none, true, unasked), Some(Work::SpillAlembic));
    }

    #[test]
    fn an_alembic_faces_its_crucible() {
        assert_eq!(behind([1, 2, 3], "north"), Some([1, 2, 2]));
        assert_eq!(behind([1, 2, 3], "south"), Some([1, 2, 4]));
        assert_eq!(behind([1, 2, 3], "west"), Some([0, 2, 3]));
        assert_eq!(behind([1, 2, 3], "east"), Some([2, 2, 3]));
        assert_eq!(behind([1, 2, 3], "up"), None);
    }

    #[test]
    fn pouring_sounds_up_to_two_fifths_higher() {
        assert!((pour_pitch(0.0) - 1.0).abs() < 1e-6);
        assert!((pour_pitch(1.0) - 1.4).abs() < 1e-6);
    }
}
