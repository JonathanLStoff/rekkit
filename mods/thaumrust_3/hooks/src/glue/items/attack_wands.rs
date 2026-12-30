//! Glue for the attack wands, and for what all charged wands share: wear, Charging and the count of a pull.

use crate::glue::aura;
use crate::glue::entities::projectiles::shoot_frost_shard;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use tc::items::charged_wand::{ChargedWand, Enchants, MEND_VIS, PULL_TICKS, Pulls};

/// The slots a wand charges in: the main inventory and, new since the original, the off hand.
const MAIN_SLOTS: std::ops::Range<i32> = 0..36;
const OFF_HAND: i32 = -106;
const BREAK_SOUND: &str = "minecraft:entity.item.break";
const BREAK_VOLUME: f32 = 0.8;

const PLAYER: &str = "minecraft:player";
const FIRE_RANGE: f64 = 17.0;
pub(super) const LIGHTNING_RANGE: f64 = 20.0;
const FIRE_HIT_SECONDS: i32 = 5;
const LIGHTNING_HIT_DAMAGE: f32 = 4.0;
const FROST_SOUND: &str = "thaumrust_3:ice";
const FROST_VOLUME: f32 = 0.4;

static PULLS: LazyLock<Mutex<Pulls>> = LazyLock::new(Mutex::default);
/// The hotbar slot each player's stream is held in. A pull that ends by choosing another slot wears it there.
static SLOTS: LazyLock<Mutex<HashMap<u128, usize>>> = LazyLock::new(Mutex::default);

pub fn register(r: &mut dyn Registrar) {
    for wand in ChargedWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, Charged(wand));
    }
    for stream in [Stream::Fire, Stream::Lightning] {
        let item = r.item_key(stream.wand().id());
        r.item_part(item, stream);
    }
    let item = r.item_key(ChargedWand::Frost.id());
    r.item_part(item, Frost);
}

/// The pulls of all players, on the server. Do not hold it over a call of the host.
pub fn pulls() -> MutexGuard<'static, Pulls> {
    PULLS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn slots() -> MutexGuard<'static, HashMap<u128, usize>> {
    SLOTS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn logged_out(event: &PlayerLoggedOutEvent<'_>) {
    pulls().forget(event.player);
    slots().remove(&event.player);
}

pub fn stopped() {
    pulls().clear();
    slots().clear();
}

pub fn enchants(wand: &ItemStack) -> Enchants {
    Enchants::of(&wand.enchantments())
}

/// Wears the wand held in `hand`, less what Frugal spares (`damageWand`). The engine adds Unbreaking, breaks
/// the wand with its effects and spares it in creative.
pub fn wear(host: &mut dyn ServerHost, player: PlayerRef, hand: EquipmentSlot, amount: i32) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(wand) = living.equipment(&*host, hand) else {
        return;
    };
    let amount = after_frugal(host, player, &wand, amount);
    if amount > 0 {
        living.hurt_and_break(host, hand, amount);
    }
}

/// [`wear`] for a wand in a slot of the main inventory, held or not. False once it is gone.
pub fn wear_slot(host: &mut dyn ServerHost, player: PlayerRef, slot: u32, amount: i32) -> bool {
    let place = ItemPlace::PlayerSlot {
        player: player.uuid(),
        slot: slot.cast_signed(),
    };
    let Some(wand) = place.stack(host) else {
        return false;
    };
    let amount = after_frugal(host, player, &wand, amount);
    let level = player.entity().level(&*host);
    let Some(level) = level.filter(|_| amount > 0) else {
        return true;
    };
    let worn = match wand.hurt_and_break(host, level, amount, Some(player)) {
        Ok(worn) => worn,
        Err(error) => {
            log::error!("a wand did not wear: {error:?}");
            return true;
        }
    };
    let left = worn.is_some();
    if let Err(error) = player.set_inventory_slot(host, slot, worn) {
        log::error!("a worn wand was not put back: {error:?}");
        return true;
    }
    if !left && let Some(at) = player.entity().position(&*host) {
        let source = SoundSource::Players;
        level.play_sound(host, BREAK_SOUND, at, source, BREAK_VOLUME, 1.0);
    }
    left
}

fn after_frugal(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    wand: &ItemStack,
    amount: i32,
) -> i32 {
    let enchants = enchants(wand);
    if enchants.frugal == 0 {
        return amount;
    }
    let level = player.entity().level(&*host);
    let worn = level.and_then(|level| {
        level.with_random(host, |random| enchants.wear(amount, || random.next_float()))
    });
    worn.unwrap_or(amount)
}

/// Charging, and the look of a wand that wears or mends.
struct Charged(ChargedWand);

#[mod_api::horizon_part]
impl ItemPart for Charged {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !MAIN_SLOTS.contains(&event.slot) && event.slot != OFF_HAND {
            return;
        }
        let damage = event.stack.damage();
        if damage == 0 {
            return;
        }
        let Some(player) = host.acting_player() else {
            return;
        };
        let Some(age) = player.entity().tick_count(&*host) else {
            return;
        };
        let Some(mended) = self.0.mended(enchants(event.stack), damage, age) else {
            return;
        };
        let Some(at) = player.entity().position(&*host) else {
            return;
        };
        // As in the original, a creative player's wand takes the vis but does not mend.
        if !aura::draw_vis(host, at, MEND_VIS, true) || player.is_creative(&*host) == Some(true) {
            return;
        }
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        let done = host.transaction(|host, tx| {
            let edited = place.edit(host, tx, |stack| stack.set_damage(mended));
            if edited { Ok(()) } else { Err(()) }
        });
        if done.is_err() {
            log::error!("a wand was not mended in slot {}", event.slot);
        }
    }

    /// `canRepair = false`: two worn ones do not make a better one, in the crafting grid or the grindstone.
    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }

    /// A wand that only wore or mended stays up in the hand.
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

/// The two wands that are held down for a stream (`ItemWandFire`, `ItemWandLightning`). What it looks like is
/// drawn elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stream {
    Fire,
    Lightning,
}

impl Stream {
    fn wand(self) -> ChargedWand {
        match self {
            Self::Fire => ChargedWand::Fire,
            Self::Lightning => ChargedWand::Lightning,
        }
    }

    /// The sound of the `count`th tick of a pull, from 1.
    fn sound(self, count: i32) -> Option<&'static str> {
        let (sound, period) = match self {
            Self::Fire => ("thaumrust_3:fireloop", 10),
            Self::Lightning => ("thaumrust_3:shock", 2),
        };
        (count % period == 1).then_some(sound)
    }

    fn damage(self, potency: u32) -> f32 {
        let base = match self {
            Self::Fire => 2,
            Self::Lightning => 3,
        };
        (base + potency) as f32
    }

    /// What the stream reaches in this tick.
    fn strike(self, host: &mut dyn ServerHost, player: PlayerRef, potency: u32) {
        let me = Some(player.entity());
        let damage = self.damage(potency);
        match self {
            Self::Fire => {
                for target in burnt(&*host, player).unwrap_or_default() {
                    ignite(host, target, 4 + potency.cast_signed());
                    target.hurt(host, "minecraft:in_fire", damage, me, me);
                }
            }
            Self::Lightning => {
                if let Some(target) = pointed(&*host, player) {
                    target.hurt(host, "minecraft:player_attack", damage, me, me);
                }
            }
        }
    }

    /// What a blow with the wand does, besides the blow itself.
    fn hit(self, host: &mut dyn ServerHost, player: PlayerRef, target: EntityRef) {
        let at = target.position(&*host);
        let level = target.level(&*host);
        let (sound, volume, pitch) = match self {
            Self::Fire => {
                ignite(host, target, FIRE_HIT_SECONDS);
                let roll =
                    level.and_then(|level| level.with_random(host, |random| random.next_float()));
                let pitch = roll.unwrap_or(0.5) * 0.4 + 0.8;
                ("minecraft:block.fire.extinguish", 1.0, pitch)
            }
            Self::Lightning => {
                let me = Some(player.entity());
                let kind = "minecraft:player_attack";
                target.hurt(host, kind, LIGHTNING_HIT_DAMAGE, me, me);
                ("thaumrust_3:shock", 0.25, 1.0)
            }
        };
        wear(host, player, EquipmentSlot::MainHand, 1);
        if let (Some(level), Some(at)) = (level, at) {
            level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
        }
    }

    /// Charges a pull that is over to the wand, also when another slot was chosen meanwhile.
    fn charge(self, host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
        let wand = self.wand();
        let id = player.uuid();
        let count = pulls().end(id, wand);
        let used = slots().remove(&id);
        if count == 0 {
            return;
        }
        let selected = player.selected_slot(&*host);
        let off_hand = matches!(hand, Hand::Off);
        let slot = if off_hand {
            OFF_HAND
        } else if let Some(slot) = used.or(selected) {
            slot as i32
        } else {
            return;
        };
        let place = ItemPlace::PlayerSlot { player: id, slot };
        let Some(stack) = place.stack(host) else {
            return;
        };
        if stack.item().id(&*host) != wand.id() {
            return;
        }
        let amount = wand.pull_wear(count, stack.damage());
        if off_hand {
            wear(host, player, EquipmentSlot::OffHand, amount);
        } else if used.is_none() || used == selected {
            wear(host, player, EquipmentSlot::MainHand, amount);
        } else {
            wear_slot(host, player, slot.cast_unsigned(), amount);
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Stream {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = PULL_TICKS;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Bow;
    }

    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let Some(player) = host.acting_player().filter(|_| event.entity.is_none()) else {
            return;
        };
        let (wand, id) = (self.wand(), player.uuid());
        let slot = player.selected_slot(&*host);
        let count = {
            let mut pulls = pulls();
            if event.remaining >= PULL_TICKS {
                // A pull that ended without a word, as when the wand was taken out of the hand.
                pulls.forget(id);
            }
            pulls.add(id, wand, 1)
        };
        if count == 1
            && let Some(slot) = slot
        {
            slots().insert(id, slot);
        }
        let me = player.entity();
        if let Some(sound) = self.sound(count)
            && let (Some(level), Some(at)) = (me.level(&*host), me.position(&*host))
        {
            level.play_sound(host, sound, at, SoundSource::Players, 0.25, 1.0);
        }
        self.strike(host, player, enchants(event.stack).potency);
        if wand.pull_ends(count, event.stack.damage())
            && let Some(living) = host.living(me)
        {
            living.release_using_item(host);
        }
    }

    /// Every end of a pull: let go, run out, or another slot chosen.
    fn on_stop_using(&self, host: HostSide<'_>, event: &mut OnStopUsingEvent<'_>) {
        if let HostSide::Server(host) = host
            && event.entity.is_none()
            && let Some(player) = host.acting_player()
        {
            self.charge(host, player, event.hand);
        }
    }

    /// A blow that landed on a mob.
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        if let Some(player) = host.acting_player()
            && let Some(target) = event.entity_ref(&*host)
        {
            self.hit(host, player, target);
        }
    }

    /// A blow at another player, of which `hurt_enemy` is not told.
    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        if event.kind == PLAYER
            && let Some(player) = host.player(event.player)
            && let Some(target) = host.entity(event.entity.cast_unsigned())
            && may_harm(&*host, player, target)
        {
            self.hit(host, player, target);
        }
        Flow::Continue
    }
}

/// The Wand of Frost (`ItemWandFrost`): a shard for every click, with no cooldown.
struct Frost;

#[mod_api::horizon_part]
impl ItemPart for Frost {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host
            && let Some(player) = host.player(event.player)
        {
            let hand = match event.hand {
                Hand::Main => EquipmentSlot::MainHand,
                Hand::Off => EquipmentSlot::OffHand,
            };
            throw_shard(host, player, hand, enchants(event.stack).potency);
        }
        // The client swings the hand and tells the server.
        Some(InteractionResult::Success)
    }
}

/// Only a shard that was thrown wears the wand; the sound comes either way.
fn throw_shard(host: &mut dyn ServerHost, player: PlayerRef, hand: EquipmentSlot, potency: u32) {
    let me = player.entity();
    let (Some(owner), Some(level)) = (host.living(me), me.level(&*host)) else {
        return;
    };
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    if shoot_frost_shard(host, &dimension, owner, potency) {
        wear(host, player, hand, 1);
    }
    let roll = level.with_random(host, |random| random.next_float());
    if let Some(at) = me.position(&*host) {
        let (source, pitch) = (SoundSource::Players, frost_pitch(roll.unwrap_or(0.5)));
        level.play_sound(host, FROST_SOUND, at, source, FROST_VOLUME, pitch);
    }
}

/// From 1.0 to 1.1, for a `roll` from 0 to 1.
fn frost_pitch(roll: f32) -> f32 {
    1.0 + roll * 0.1
}

/// Burns for so many seconds, or on if it burns for longer already.
fn ignite(host: &mut dyn ServerHost, target: EntityRef, seconds: i32) {
    let ticks = seconds * 20;
    if target.fire_ticks(&*host).unwrap_or(0) < ticks {
        target.set_remaining_fire_ticks(host, ticks);
    }
}

/// False only for a player that this one may not hurt.
fn may_harm(host: &dyn ServerHost, player: PlayerRef, target: EntityRef) -> bool {
    let other = host.living(target).and_then(|living| living.player(host));
    other.is_none_or(|other| {
        other.is_spectator(host) != Some(true) && player.can_harm(host, other) == Some(true)
    })
}

/// The things without life that the original can hit (`canBeCollidedWith`).
fn hittable(kind: &str) -> bool {
    const WHOLE: [&str; 7] = [
        "painting",
        "item_frame",
        "glow_item_frame",
        "end_crystal",
        "fireball",
        "tnt",
        "falling_block",
    ];
    const ENDS: [&str; 3] = ["boat", "raft", "minecart"];
    kind.strip_prefix("minecraft:")
        .is_some_and(|name| WHOLE.contains(&name) || ENDS.iter().any(|end| name.ends_with(end)))
}

/// What the player can see and hit within `range` along `look`, with its box.
fn in_sight(
    host: &dyn ServerHost,
    player: PlayerRef,
    look: [f64; 3],
    range: f64,
    grow: f64,
) -> Option<Vec<(EntityRef, Box3)>> {
    let me = player.entity();
    let eyes = host.living(me)?;
    let [min, max] = swept(me.bounding_box(host)?, look, range, grow);
    let near = me.level(host)?.entities_in(host, min, max)?;
    let seen = near.into_iter().filter(|&other| {
        let thing = || {
            other
                .kind(host)
                .is_some_and(|kind| hittable(&kind.id(host)))
        };
        other != me
            && other.is_alive(host) == Some(true)
            && (host.living(other).is_some() || thing())
            && may_harm(host, player, other)
            && eyes.has_line_of_sight(host, other) == Some(true)
    });
    let boxed = seen.filter_map(|other| Some((other, other.bounding_box(host)?)));
    Some(boxed.collect())
}

/// All that the fire reaches. As in the original, its line starts at the player's feet.
fn burnt(host: &dyn ServerHost, player: PlayerRef) -> Option<Vec<EntityRef>> {
    let me = player.entity();
    let (from, look) = (me.position(host)?, me.view_vector(host)?);
    let mut found = in_sight(host, player, look, FIRE_RANGE, 1.0)?;
    found.retain(|&(other, bounds)| {
        let bounds = grown(bounds, [1.0, 1.25, 1.0]);
        other.fire_immune(host) != Some(true) && enters(bounds, from, look, FIRE_RANGE).is_some()
    });
    Some(found.into_iter().map(|(other, _)| other).collect())
}

/// The nearest thing on the look line (`Utils#getPointedEntity`): what the lightning hits and is drawn to.
pub(super) fn pointed(host: &dyn ServerHost, player: PlayerRef) -> Option<EntityRef> {
    let me = player.entity();
    let (from, look) = (me.eye_position(host)?, me.view_vector(host)?);
    let found = in_sight(host, player, look, LIGHTNING_RANGE, 1.1)?;
    let on_line = found.into_iter().filter_map(|(other, bounds)| {
        let at = enters(grown(bounds, [0.8; 3]), from, look, LIGHTNING_RANGE)?;
        Some((other, at))
    });
    let nearest = on_line.min_by(|a, b| a.1.total_cmp(&b.1));
    nearest.map(|(other, _)| other)
}

/// The lowest and the highest corner.
type Box3 = [[f64; 3]; 2];

fn grown([min, max]: Box3, by: [f64; 3]) -> Box3 {
    [
        std::array::from_fn(|i| min[i] - by[i]),
        std::array::from_fn(|i| max[i] + by[i]),
    ]
}

/// The box around all that `bounds` passes on its way along `look`, and `grow` more.
fn swept([min, max]: Box3, look: [f64; 3], range: f64, grow: f64) -> Box3 {
    let way = look.map(|part| part * range);
    let passed = [
        std::array::from_fn(|i| min[i] + way[i].min(0.0)),
        std::array::from_fn(|i| max[i] + way[i].max(0.0)),
    ];
    grown(passed, [grow; 3])
}

/// How far along `look` the box is entered, 0 from inside it; `None` if not within `range`.
fn enters([min, max]: Box3, from: [f64; 3], look: [f64; 3], range: f64) -> Option<f64> {
    let (mut near, mut far) = (0.0_f64, range);
    for i in 0..3 {
        if look[i].abs() < 1e-9 {
            if from[i] < min[i] || from[i] > max[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[i] - from[i]) / look[i], (max[i] - from[i]) / look[i]);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AHEAD: [f64; 3] = [0.0, 0.0, 1.0];
    const EYES: [f64; 3] = [0.0, 1.62, 0.0];

    fn golem(x: f64, z: f64) -> Box3 {
        [[x - 0.75, 0.0, z - 0.75], [x + 0.75, 2.75, z + 0.75]]
    }

    #[test]
    fn potency_adds_damage() {
        let hits = |stream: Stream| [0, 3].map(|level| stream.damage(level));
        assert_eq!(hits(Stream::Fire), [2.0, 5.0]);
        assert_eq!(hits(Stream::Lightning), [3.0, 6.0]);
    }

    #[test]
    fn the_shard_sounds_at_1_to_1_1() {
        assert_eq!([0.0, 1.0].map(frost_pitch), [1.0, 1.1]);
    }

    #[test]
    fn sounds_come_every_10_and_every_2_ticks() {
        let ticks = |stream: Stream| {
            let heard = (1..=PULL_TICKS).filter(|&count| stream.sound(count).is_some());
            heard.collect::<Vec<_>>()
        };
        assert_eq!(ticks(Stream::Fire), [1, 11, 21, 31, 41]);
        assert_eq!(ticks(Stream::Lightning).len(), 25);
        assert_eq!(ticks(Stream::Lightning)[..3], [1, 3, 5]);
    }

    #[test]
    fn the_line_reaches_as_far_as_its_range() {
        let hit = |x, z| enters(golem(x, z), EYES, AHEAD, FIRE_RANGE);
        assert_eq!(hit(0.0, 10.75), Some(10.0));
        assert_eq!(hit(0.0, 20.0), None);
        assert_eq!(hit(6.0, 10.0), None);
        assert_eq!(hit(0.0, -5.0), None);
        assert_eq!(hit(0.0, 0.0), Some(0.0));
    }

    #[test]
    fn a_grown_box_is_hit_beside_the_line() {
        let beside = golem(1.5, 5.0);
        assert_eq!(enters(beside, EYES, AHEAD, FIRE_RANGE), None);
        let beside = grown(beside, [1.0, 1.25, 1.0]);
        assert_eq!(enters(beside, EYES, AHEAD, FIRE_RANGE), Some(3.25));
    }

    #[test]
    fn the_search_covers_the_way_in_either_direction() {
        let me = [[-0.25, 0.0, -0.25], [0.25, 1.75, 0.25]];
        let [min, max] = swept(me, [0.0, 0.0, -1.0], FIRE_RANGE, 1.0);
        assert_eq!(min, [-1.25, -1.0, -18.25]);
        assert_eq!(max, [1.25, 2.75, 1.25]);
    }

    #[test]
    fn things_without_life_are_hit_but_not_items_or_arrows() {
        for kind in ["oak_boat", "bamboo_raft", "chest_minecart", "painting"] {
            assert!(hittable(&format!("minecraft:{kind}")), "{kind}");
        }
        for kind in ["item", "arrow", "experience_orb"] {
            assert!(!hittable(&format!("minecraft:{kind}")), "{kind}");
        }
        assert!(!hittable("other:oak_boat"));
    }

    /// Those with `canRepair = false` or `setNoRepair`; the inkwell sets `canRepair = true`.
    #[test]
    fn the_wands_and_the_hole_refuse_to_be_joined() {
        use mod_api::__private::{item_listens, part_tests::install_parts_fixture};
        let mods = || {
            vec![ModEntry::new(
                "thaumrust_3",
                Box::new(crate::Thaumcraft3Hooks),
            )]
        };
        mod_api::testing::with_mods(mods().into(), || {
            install_parts_fixture(&mods()).unwrap();
            let asked = |item: &str| {
                [HookId::IsCombineRepairable, HookId::CanGrindstoneRepair]
                    .map(|hook| item_listens(hook, item))
            };
            for wand in ChargedWand::ALL {
                assert_eq!(asked(wand.id()), [true; 2], "{wand:?}");
            }
            assert_eq!(asked(tc::portable_hole::ITEM), [true; 2]);
            assert_eq!(asked("thaumrust_3:scribing_tools"), [false; 2]);
        });
    }
}
