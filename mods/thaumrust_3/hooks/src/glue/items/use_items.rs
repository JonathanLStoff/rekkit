//! Glue for the items used by right click: the golem placers, the alumentum and the magic hand mirror. The arcane
//! keys are in `glue::blocks::warding`.
//!
//! A placer's `minecraft:custom_data` is `core`, an int from 0 to 4, and `deco`, a string of accessory letters.
//! Without accessories there is no `deco`, and a basic core alone writes neither, so that equal placers stack.

use crate::glue::blocks::magic_mirror::Worlds;
use crate::glue::blocks::{hand_mirror_calls, hand_mirror_screen, magic_mirror_transport};
use crate::glue::entities::golems::body::{NewGolem, spawn_golem};
use crate::glue::entities::projectiles;
use crate::glue::tooltip::{DARK_GREEN, GREY};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::bridge;
use std::collections::HashMap;
use tc::golems::state::{ANY_COLOR, Accessories, Core, GolemKind, placer_tooltip};
use tc::hand_mirror_screen::ITEM as HAND_MIRROR;
use tc::magic_mirror::{BLOCK as MIRROR, Found, LINK_SOUND, Mirrors, Place};

const MOD: &str = "thaumrust_3:";
/// The item models' property: the number of a placer's core.
const GOLEM_CORE: &str = "thaumrust_3:golem_core";
const NOT_HERE: &str = "The golem cannot be placed here.";
const NO_INVENTORY: &str = "Not a valid inventory.";
const LINK_ESTABLISHED: &str = "Link established.";
const DARK_GREEN_CODE: &str = "\u{a7}2";

pub fn register(r: &mut dyn Registrar) {
    for kind in GolemKind::ALL {
        let item = r.item_key(&format!("{MOD}{}", kind.placer_name()));
        r.item_part(item, Placer(kind));
    }
    let alumentum = r.item_key(projectiles::ALUMENTUM);
    r.item_part(alumentum, Alumentum);
    let shard = r.item_key(projectiles::FROST_SHARD);
    r.item_part(shard, ShardPicture);
    let mirror = r.item_key(HAND_MIRROR);
    r.item_part(mirror, HandMirror);
}

/// The core and accessories a placer's data names.
fn contents(data: &HashMap<String, String>) -> (Core, Accessories) {
    let core = data.get("core").and_then(|core| core.parse().ok());
    let letters = data.get("deco").map_or("", String::as_str);
    (
        Core::from_number(core.unwrap_or(0)),
        Accessories::from_letters(letters),
    )
}

/// The `minecraft:custom_data` of a placer with this core and these accessories; None for a plain one. For
/// whoever turns a golem back into its item. Do not use `bridge::set_custom_data`: it writes the core as text,
/// which neither stacks with the creative tab's placers nor matches the contract.
pub fn placer_data(core: Core, accessories: &Accessories) -> Option<Compound> {
    let number = Core::ALL.into_iter().position(|c| c == core)?;
    if number == 0 && accessories.is_empty() {
        return None;
    }
    let mut data = Compound::default();
    data.insert("core".into(), Tag::Int(i32::try_from(number).ok()?));
    if !accessories.is_empty() {
        data.insert(
            "deco".into(),
            Tag::String(accessories.letters().as_str().into()),
        );
    }
    Some(data)
}

/// What the player is told if this golem cannot stand at that side of the block; None if it can.
fn refusal(kind: GolemKind, block: &str, side: Side, inventory: bool) -> Option<&'static str> {
    use GolemKind::{AdvancedStone, IronGuardian, Stone, Straw, Tallow};
    match kind {
        Straw | IronGuardian => None,
        Tallow => {
            let works = ["thaumrust_3:crucible", "thaumrust_3:arcane_alembic"].contains(&block);
            (!works).then_some(NOT_HERE)
        }
        _ => {
            let furnace = [
                "minecraft:furnace",
                "minecraft:blast_furnace",
                "minecraft:smoker",
            ]
            .contains(&block);
            let beside = !matches!(side, Side::Up | Side::Down);
            let wrong_side = furnace && beside && !matches!(kind, Stone | AdvancedStone);
            // The altar's tile is a kind of the worktable's in the original.
            let wand_table =
                ["thaumrust_3:arcane_worktable", "thaumrust_3:infusion_altar"].contains(&block);
            let fits = inventory && !wrong_side && !wand_table;
            (!fits).then_some(NO_INVENTORY)
        }
    }
}

/// How far above the floor of its block the golem starts: fences are higher than their block. As in the
/// original, a nether brick fence lifts it on every side and a wooden one only on top.
fn lift(wooden_fence: bool, nether_fence: bool, side: Side) -> f64 {
    if nether_fence || (wooden_fence && side == Side::Up) {
        0.5
    } else {
        0.0
    }
}

/// The middle of the block on that side of `pos`.
fn beside(pos: [i32; 3], side: Side, lift: f64) -> [f64; 3] {
    let [dx, dy, dz] = side.offset();
    [
        f64::from(pos[0] + dx) + 0.5,
        f64::from(pos[1] + dy) + lift,
        f64::from(pos[2] + dz) + 0.5,
    ]
}

fn has_inventory(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], side: Side) -> bool {
    let face = match side {
        Side::Down => Direction::Down,
        Side::Up => Direction::Up,
        Side::North => Direction::North,
        Side::South => Direction::South,
        Side::West => Direction::West,
        Side::East => Direction::East,
    };
    [None, Some(face)]
        .into_iter()
        .any(|face| level.capability(host, &ITEMS, pos, face).is_some())
}

fn place(
    host: &mut dyn ServerHost,
    kind: GolemKind,
    stack: &ItemStack,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let player = host.player(click.player)?;
    let side = Side::ALL
        .into_iter()
        .find(|side| side.offset() == click.hit.face)?;
    let block = level.block(host, click.pos)?;
    let id = block.id(host);
    let inventory = has_inventory(host, level, click.pos, side);
    if let Some(message) = refusal(kind, &id, side, inventory) {
        if let Err(error) = player.tell(host, Text::literal(message)) {
            log::error!("a golem placer's refusal was not told: {error:?}");
        }
        // The block's own use follows, as in the original.
        return None;
    }
    let wooden = host.block_in_tag(block, "minecraft:wooden_fences") == Some(true);
    let lift = lift(wooden, id == "minecraft:nether_brick_fence", side);
    let (core, accessories) = contents(&bridge::custom_data(stack));
    let golem = NewGolem {
        kind,
        core,
        accessories,
        color: ANY_COLOR,
        position: beside(click.pos, side, lift),
        side,
        owner: player.entity().name(host).unwrap_or_default(),
    };
    if spawn_golem(host, level, golem).is_none() {
        log::error!("a {} was not placed", kind.entity_name());
        return Some(InteractionResult::Fail);
    }
    if player.is_creative(host) != Some(true) {
        use_one(host, player, click.hand);
    }
    Some(InteractionResult::SuccessServer)
}

fn slot(hand: Hand) -> EquipmentSlot {
    match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    }
}

/// Takes one item from that hand.
pub fn use_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let slot = slot(hand);
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let left = living.equipment(host, slot).and_then(|held| held.shrink(1));
    if let Err(error) = living.set_equipment(host, slot, left) {
        log::error!("a used item was not used up: {error:?}");
    }
}

/// The tooltip's lines, each with its colour.
fn tooltip_lines(core: Core, accessories: &Accessories) -> Vec<(String, u32)> {
    placer_tooltip(core, accessories)
        .into_iter()
        .map(|line| match line.strip_prefix(DARK_GREEN_CODE) {
            Some(names) => (names.to_string(), DARK_GREEN),
            None => (line, GREY),
        })
        .collect()
}

pub fn model_properties(event: &mut RegisterSelectItemModelPropertyEvent<'_>) {
    event.properties.push(GOLEM_CORE.into());
}

/// Answers [`GOLEM_CORE`], whatever accessories the placer has.
pub fn model_property(event: &mut ItemModelSelectPropertyEvent<'_>) {
    if event.property == GOLEM_CORE {
        *event.value = bridge::custom_data(event.stack).remove("core");
    }
}

struct Placer(GolemKind);

#[mod_api::horizon_part]
impl ItemPart for Placer {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        place(host, self.0, event.stack, event.click)
    }

    /// The click ends here on both sides, so that the off hand is not used after it.
    fn use_on(&self, _: HostSide<'_>, _: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        Some(InteractionResult::Fail)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let (core, accessories) = contents(&bridge::custom_data(event.stack));
        for (line, colour) in tooltip_lines(core, &accessories) {
            event.lines.push((Text::literal(line), colour));
        }
    }
}

/// Throws one alumentum from that hand; used up outside creative. None when nothing was thrown.
fn throw_one(host: &mut dyn ServerHost, event: &UseItemEvent<'_>) -> Option<()> {
    let player = host.player(event.player)?;
    let level = player.entity().level(host)?;
    let owner = host.living(player.entity())?;
    if !projectiles::throw_alumentum(host, level, owner, event.stack) {
        return None;
    }
    if player.is_creative(host) != Some(true) {
        use_one(host, player, event.hand);
    }
    Some(())
}

struct Alumentum;

#[mod_api::horizon_part]
impl ItemPart for Alumentum {
    /// Always answers, on both sides: without one the engine throws the item itself, as a snowball. The
    /// original does not swing the hand.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host
            && throw_one(host, event).is_none()
        {
            log::error!("an alumentum was not thrown");
            return Some(InteractionResult::Fail);
        }
        Some(InteractionResult::Consume)
    }

    fn dispense_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseItemEvent<'_>,
    ) -> Option<Dispensed> {
        projectiles::dispense_alumentum(host, event)
    }
}

/// The frost shard's item is only the picture of the thrown shard: the engine must not throw it by hand.
struct ShardPicture;

#[mod_api::horizon_part]
impl ItemPart for ShardPicture {
    fn use_item(&self, _: HostSide<'_>, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        Some(InteractionResult::Fail)
    }
}

/// Puts a changed hand mirror back in the hand. False if it was refused.
fn hold(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, mirror: ItemStack) -> bool {
    let Some(living) = host.living(player.entity()) else {
        return false;
    };
    let held = living.set_equipment(host, slot(hand), Some(mirror));
    if let Err(error) = &held {
        log::error!("a hand mirror was not changed: {error:?}");
    }
    held.is_ok()
}

/// The hand mirror used on a block (`ItemHandMirror#onItemUseFirst`). None if that is no magic mirror.
fn link_mirror(host: &mut dyn ServerHost, stack: &ItemStack, click: &BlockClick<'_>) -> Option<()> {
    let place = Place::new(click.dimension.key().id(), click.pos);
    if !matches!(Worlds(host).get(&place), Found::Mirror(_)) {
        return None;
    }
    let player = host.player(click.player)?;
    // A copy, so that a name given to it stays.
    let mut linked = stack.clone();
    bridge::set_custom_data(&mut linked, &place.to_item(), None);
    linked.set_glint_override(host, Some(true));
    if hold(host, player, click.hand, linked) {
        let level = host.level(&place.dimension)?;
        let (sound, volume, pitch) = LINK_SOUND;
        let at = place.pos.map(f64::from);
        level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
        magic_mirror_transport::tell(host, player, LINK_ESTABLISHED);
    }
    Some(())
}

/// The linked hand mirror used otherwise (`ItemHandMirror#a:67-90`): its screen, or the end of its link. If
/// another part of the server has the other mirror, that follows with its answer; nothing if there is no such
/// dimension.
fn open_mirror(host: &mut dyn ServerHost, event: &UseItemEvent<'_>, link: &Place) -> Option<()> {
    let player = host.player(event.player)?;
    match Worlds(host).get(link) {
        Found::Unreachable => hand_mirror_calls::ask(host, player, link),
        Found::Mirror(_) => {
            hand_mirror_screen::open(host, player, event.stack);
        }
        Found::Nothing => {
            let mut mirror = event.stack.clone();
            magic_mirror_transport::break_link(host, player, &mut mirror);
            hold(host, player, event.hand, mirror);
        }
    }
    Some(())
}

struct HandMirror;

#[mod_api::horizon_part]
impl ItemPart for HandMirror {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        link_mirror(host, event.stack, event.click).map(|()| InteractionResult::SuccessServer)
    }

    /// Ends a click on a magic mirror on the client too, also a sneaking one: else the use in the air would follow
    /// and open the screen at once.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let level = host.level(host.dimension())?;
        let block = level.block(&*host, event.pos)?;
        (block.id(&*host) == MIRROR).then_some(InteractionResult::Success)
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let link = Place::from_item(&bridge::custom_data(event.stack))?;
        if let HostSide::Server(host) = host {
            open_mirror(host, event, &link)?;
        }
        Some(InteractionResult::Consume)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(link) = Place::from_item(&bridge::custom_data(event.stack)) {
            event.lines.push((Text::literal(link.tooltip()), GREY));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GolemKind::*;

    const CHEST: &str = "minecraft:chest";
    const FURNACE: &str = "minecraft:furnace";

    fn data(entries: &[(&str, &str)]) -> HashMap<String, String> {
        let entries = entries.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        entries.collect()
    }

    #[test]
    fn a_placer_names_its_core_and_accessories() {
        assert_eq!(contents(&data(&[])), (Core::Basic, Accessories::default()));
        let (core, accessories) = contents(&data(&[("core", "4"), ("deco", "HVP")]));
        assert_eq!(core, Core::Strength);
        assert_eq!(accessories.letters(), "HVP");
    }

    #[test]
    fn a_placers_data_reads_back_and_a_plain_one_has_none() {
        assert_eq!(placer_data(Core::Basic, &Accessories::default()), None);
        for core in Core::ALL {
            for letters in ["", "HVP", "FGB"] {
                let accessories = Accessories::from_letters(letters);
                if let Some(data) = placer_data(core, &accessories) {
                    assert!(matches!(data.get(&"core".into()), Some(Tag::Int(_))));
                    assert_eq!(data.contains_key(&"deco".into()), !letters.is_empty());
                    assert_eq!(contents(&bridge::nbt(&data)), (core, accessories));
                }
            }
        }
    }

    #[test]
    fn the_tooltip_has_the_core_in_grey_and_the_accessories_in_dark_green() {
        let lines = |entries: &[(&str, &str)]| {
            let (core, accessories) = contents(&data(entries));
            tooltip_lines(core, &accessories)
        };
        assert_eq!(lines(&[]), []);
        for (core, word) in [
            ("1", "Fast"),
            ("2", "Smart"),
            ("3", "Perceptive"),
            ("4", "Strong"),
        ] {
            assert_eq!(lines(&[("core", core)]), [(word.to_string(), GREY)]);
        }
        assert_eq!(
            lines(&[("core", "1"), ("deco", "FGB")]),
            [
                ("Fast".to_string(), GREY),
                ("Spectacles Bowtie Fez".to_string(), DARK_GREEN)
            ]
        );
    }

    #[test]
    fn straw_and_guardian_stand_anywhere_and_tallow_at_its_work() {
        for kind in [Straw, IronGuardian] {
            assert_eq!(refusal(kind, "minecraft:stone", Side::North, false), None);
        }
        for block in ["thaumrust_3:crucible", "thaumrust_3:arcane_alembic"] {
            assert_eq!(refusal(Tallow, block, Side::North, false), None);
        }
        for (block, inventory) in [("minecraft:stone", false), (CHEST, true)] {
            assert_eq!(refusal(Tallow, block, Side::Up, inventory), Some(NOT_HERE));
        }
    }

    #[test]
    fn the_others_need_an_inventory_and_only_stone_takes_a_furnaces_sides() {
        for kind in [Wood, Clay, Stone, AdvancedClay, AdvancedStone] {
            let stone_kind = matches!(kind, Stone | AdvancedStone);
            for side in Side::ALL {
                let beside = !matches!(side, Side::Up | Side::Down);
                let refused = (beside && !stone_kind).then_some(NO_INVENTORY);
                assert_eq!(refusal(kind, FURNACE, side, true), refused);
                assert_eq!(refusal(kind, CHEST, side, true), None);
                for (block, inventory) in [
                    ("minecraft:stone", false),
                    ("thaumrust_3:crucible", false),
                    ("thaumrust_3:arcane_worktable", true),
                    ("thaumrust_3:infusion_altar", true),
                ] {
                    let told = refusal(kind, block, side, inventory);
                    assert_eq!(told, Some(NO_INVENTORY));
                }
            }
        }
    }

    #[test]
    fn it_stands_in_the_block_beside_and_higher_at_a_fence() {
        assert_eq!(beside([3, 64, -7], Side::North, 0.0), [3.5, 64.0, -7.5]);
        assert_eq!(beside([3, 64, -7], Side::Up, 0.5), [3.5, 65.5, -6.5]);
        assert_eq!(lift(true, false, Side::Up), 0.5);
        assert_eq!(lift(true, false, Side::East), 0.0);
        assert_eq!(lift(false, true, Side::East), 0.5);
        assert_eq!(lift(false, false, Side::Up), 0.0);
    }
}
