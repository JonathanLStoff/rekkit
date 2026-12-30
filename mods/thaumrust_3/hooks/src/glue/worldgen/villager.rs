//! The wizard villager's profession (`Thaumcraft#load`, `VillageManager`): what it is, how a wizard keeps it
//! without a work block, his offers, and how the wizard tower gets its wizard.
//!
//! The offers are ours, not a trade set's: a set cannot roll what is given, and draws each level without looking at
//! what he holds. He has one for each level, [`settle`] adds those he lacks, and the game saves them with him.
//!
//! The game restocks a villager at his work block, and he has none. He refills his offers from trading alone, as
//! the villagers of the original's game (`EntityVillager`, 1.4.7) do: see [`refill`].

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tc::worldgen::wizard_trades::{
    Items, MAX_USES, REFILL_AFTER, items, more_uses, next_offer, refills,
};

pub const WIZARD: &str = "thaumrust_3:wizard";
const VILLAGER: &str = "minecraft:villager";

/// The highest level of a villager.
const LEVELS: i32 = 5;
/// What a trade gives the wizard. A trade set's own default, as is no discount.
const TRADE_XP: i32 = 1;

/// The items of the offers.
static ITEMS: OnceLock<HashMap<&'static str, ItemKey>> = OnceLock::new();
/// Villagers someone traded with, until their offers are settled and refilled.
static TRADED: Mutex<Vec<Traded>> = Mutex::new(Vec::new());
/// How long the regeneration lasts that a refill gives him, in ticks.
const REGENERATION: i32 = 200;
/// How long one waits whom no level and no part of one has. One who comes back is [`joined`].
const UNSEEN: Duration = Duration::from_secs(10);

/// A villager someone traded with. Not saved, nor was the original's timer: see [`Traded::stuck`].
struct Traded {
    id: u32,
    /// When a level last had him.
    seen: Instant,
    /// The offers traded since the last tick.
    offers: Vec<Items>,
    /// The ticks until he refills his offers, if he does.
    refill: Option<u32>,
}

impl Traded {
    fn new(id: u32) -> Self {
        Self {
            id,
            seen: Instant::now(),
            offers: Vec::new(),
            refill: None,
        }
    }

    /// One who comes back with his last offer (`uses` of `max_uses`) used up: only a trade of it starts the timer,
    /// so he lost it on the way and could never refill. It starts again. `None` when it can still be traded.
    fn stuck(id: u32, last: Option<(i32, i32)>) -> Option<Self> {
        let (uses, max_uses) = last?;
        (uses >= max_uses).then(|| Self {
            refill: Some(REFILL_AFTER),
            ..Self::new(id)
        })
    }

    /// Starts the timer again if one of the trades was of the last offer he holds.
    fn note(&mut self, held: &[Items]) {
        if refills(held, &std::mem::take(&mut self.offers)) {
            self.refill = Some(REFILL_AFTER);
        }
    }

    /// One tick without an open trade. Whether he refills his offers now.
    fn count(&mut self) -> bool {
        self.refill = self.refill.map(|ticks| ticks.saturating_sub(1));
        self.refill.take_if(|ticks| *ticks == 0).is_some()
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = ITEMS.set(items().map(|id| (id, r.item_key(id))).collect());
}

fn traded_with() -> MutexGuard<'static, Vec<Traded>> {
    TRADED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Puts him back to wait. A trade in another level's tick may have noted him anew meanwhile.
fn wait(villager: Traded) {
    let mut traded = traded_with();
    if let Some(known) = traded.iter_mut().find(|it| it.id == villager.id) {
        known.offers.extend(villager.offers);
        known.refill = known.refill.or(villager.refill);
    } else {
        traded.push(villager);
    }
}

/// No work block, so no point of interest either: nobody becomes a wizard, and a wizard takes no other work.
/// `None` only for a bad id.
fn definition() -> Option<ProfessionDefinition> {
    Some(ProfessionDefinition {
        key: ProfessionKey(Identifier::parse(WIZARD).ok()?),
        workstations: Vec::new(),
        held_poi: Vec::new(),
        acquirable_poi: Vec::new(),
        requested_items: Vec::new(),
        secondary_blocks: Vec::new(),
        work_sound: None,
        trades: Vec::new(),
    })
}

pub fn professions(event: &mut RegisterVillagerProfessionsEvent<'_>) {
    if let Some(wizard) = definition() {
        event.professions.register(wizard);
    }
}

/// Whether the game could take this villager's profession for want of a work block, and it is ours to keep.
/// It does so at level 1 without experience; one point is enough, and far from the next level.
fn would_lose_it(profession: &str, xp: i32) -> bool {
    profession == WIZARD && xp == 0
}

/// A wizard who joins the level, new or loaded.
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != VILLAGER {
        return;
    }
    let merchant = host.entity(event.entity).and_then(|it| host.merchant(it));
    let Some(merchant) = merchant else { return };
    if let (Some(profession), Some(xp)) = (merchant.profession(host), merchant.xp(host))
        && would_lose_it(&profession, xp)
    {
        merchant.set_xp(host, 1);
    }
    settle(host, event.entity);
    // After `settle`: an offer it adds is his last one, and can be traded.
    if merchant.profession(host).as_deref() == Some(WIZARD) {
        let offers = merchant.offers(host).unwrap_or_default();
        let last = offers.last().map(|offer| (offer.uses, offer.max_uses));
        if let Some(villager) = Traded::stuck(event.entity, last) {
            wait(villager);
        }
    }
}

/// `entity_interact`, before a trade opens: one who became a wizard or gained a level by a command.
pub fn met(host: &mut HostSide<'_>, event: &EntityInteractEvent<'_>) {
    if event.kind == VILLAGER
        && let HostSide::Server(host) = host
    {
        settle(&mut **host, event.entity.cast_unsigned());
    }
}

/// `trade_with_villager`: he may gain a level by it, just after, and may refill his offers.
pub fn traded(host: &dyn ServerHost, event: &TradeWithVillagerEvent<'_>) {
    if event.kind == VILLAGER {
        let mut villager = Traded::new(event.merchant);
        villager.offers.push(items_of(host, event.offer));
        wait(villager);
    }
}

/// `level_tick_post`: the offers of a new level, and the refill. While the host's own window shows the trade
/// nothing can be written, so he is asked again until it closes; the time to a refill stands still in any trade.
pub fn tick(host: &mut dyn ServerHost) {
    let waiting = std::mem::take(&mut *traded_with());
    for mut villager in waiting {
        let merchant = host.entity(villager.id).and_then(|it| host.merchant(it));
        let Some(merchant) = merchant else {
            // Another level or another part of this one has him.
            if villager.seen.elapsed() < UNSEEN {
                wait(villager);
            }
            continue;
        };
        if merchant.profession(host).as_deref() != Some(WIZARD) {
            continue;
        }
        villager.seen = Instant::now();
        // Before `settle`, which may put a new offer last.
        villager.note(&held(host, &merchant.offers(host).unwrap_or_default()));
        if !settle(host, villager.id) || merchant.trading_player(host).is_some() {
            wait(villager);
        } else if villager.count() {
            refill(host, merchant);
        } else if villager.refill.is_some() {
            wait(villager);
        }
    }
}

/// Gives every used-up offer more uses, adds one of a kind he lacks, and heals him.
fn refill(host: &mut dyn ServerHost, merchant: MerchantRef) {
    let entity = merchant.entity();
    let Some(offers) = merchant.offers(host) else {
        return;
    };
    let count = offers.len();
    let mut held = held(host, &offers);
    for (index, mut offer) in (0..).zip(offers) {
        let more = draw(host, entity, |below| {
            more_uses(count, offer.uses, offer.max_uses, below)
        });
        if let Some(more) = more.flatten() {
            offer.max_uses = offer.max_uses.saturating_add(more);
            if !matches!(merchant.set_offer(host, index, offer), Ok(true)) {
                log::error!("a wizard did not refill his offer {index}");
            }
        }
    }
    add_offer(host, merchant, &mut held);
    if let (Some(living), Some(regeneration)) = (
        host.living(entity),
        host.effect_key("minecraft:regeneration"),
    ) {
        let effect = ActiveEffect::new(regeneration, REGENERATION, 0, false, true, true);
        living.add_effect(host, &effect);
    }
}

/// `server_stopped`.
pub fn stopped() {
    traded_with().clear();
}

/// Gives the wizard an offer for each level that has none yet. False when his offers cannot be written now.
fn settle(host: &mut dyn ServerHost, id: u32) -> bool {
    let Some(merchant) = host.entity(id).and_then(|it| host.merchant(it)) else {
        return true;
    };
    if merchant.profession(host).as_deref() != Some(WIZARD) {
        return true;
    }
    let (Some(offers), Some(xp)) = (merchant.offers(host), merchant.xp(host)) else {
        return true;
    };
    // Writes what is there already: refused while the trade is open in the host's window, where the level read
    // here is not the newest one either.
    if !merchant.set_xp(host, xp) {
        return false;
    }
    let level = merchant.level(host).unwrap_or(1).clamp(1, LEVELS) as usize;
    let mut held = held(host, &offers);
    while held.len() < level && add_offer(host, merchant, &mut held) {}
    true
}

/// Adds an offer of a kind that is not in `held`, there too. False when he has every kind or did not take it.
fn add_offer(host: &mut dyn ServerHost, merchant: MerchantRef, held: &mut Vec<Items>) -> bool {
    let drawn = draw(host, merchant.entity(), |below| next_offer(held, below));
    let Some(offer) = drawn.flatten() else {
        return false;
    };
    let (Some(wants), Some(gives)) = (stack(offer.wants), stack(offer.gives)) else {
        return false;
    };
    let new = MerchantOffer::new(ItemCost::new(wants), None, gives, MAX_USES, TRADE_XP, 0.0);
    if !matches!(merchant.add_offer(host, new), Ok(true)) {
        log::error!("a wizard did not take the offer {offer:?}");
        return false;
    }
    held.push((offer.wants.0.to_owned(), offer.gives.0.to_owned()));
    true
}

/// Draws from the random numbers of the entity's level: `with` gets what draws one from 0 up to its argument.
fn draw<T>(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    with: impl FnOnce(&mut dyn FnMut(u32) -> u32) -> T,
) -> Option<T> {
    let level = entity.level(host)?;
    level.with_random(host, |random| {
        with(&mut |bound| {
            let drawn = random.next_int_bound(bound.cast_signed());
            drawn.map_or(0, i32::cast_unsigned)
        })
    })
}

fn held(host: &dyn ServerHost, offers: &[MerchantOffer]) -> Vec<Items> {
    offers.iter().map(|offer| items_of(host, offer)).collect()
}

fn items_of(host: &dyn ServerHost, offer: &MerchantOffer) -> Items {
    let wants = offer.base_cost_a.stack.item().id(host);
    (wants.to_string(), offer.result.item().id(host).to_string())
}

fn stack((item, count): (&str, u32)) -> Option<ItemStack> {
    ItemStack::new(*ITEMS.get()?.get(item)?, count)
}

/// Makes a wizard at `at`, for the tower. `None` when the level takes none there.
pub fn spawn_wizard(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<EntityRef> {
    let entity = level.spawn_mob(host, VILLAGER, at, SpawnReason::Structure)?;
    // He joined as a villager without work, so `joined` has not given him his point.
    let made = host
        .merchant(entity)
        .is_some_and(|merchant| merchant.set_profession(host, WIZARD) && merchant.set_xp(host, 1));
    if !made {
        entity.discard(host);
        return None;
    }
    settle(host, entity.id());
    Some(entity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wizard_has_no_work_block_and_no_trade_set() {
        let wizard = definition().unwrap();
        assert_eq!(wizard.key.0.to_string(), WIZARD);
        assert!(wizard.workstations.is_empty());
        assert!(wizard.held_poi.is_empty() && wizard.acquirable_poi.is_empty());
        // The game would add a set's offers to ours.
        assert!(wizard.trades.is_empty());
    }

    #[test]
    fn he_refills_forty_ticks_after_the_last_trade_of_his_last_offer() {
        let offer = |wants: &str| (wants.to_owned(), "minecraft:emerald".to_owned());
        let held = [offer("minecraft:bookshelf"), offer("thaumrust_3:amber")];
        let mut wizard = Traded::new(1);
        wizard.offers.push(held[0].clone());
        wizard.note(&held);
        assert_eq!(wizard.refill, None);
        assert!(!wizard.count());

        wizard.offers.push(held[1].clone());
        wizard.note(&held);
        assert!((0..10).all(|_| !wizard.count()));
        // Another trade starts the time again; one of another offer does not.
        wizard.offers.push(held[1].clone());
        wizard.note(&held);
        wizard.offers.push(held[0].clone());
        wizard.note(&held);
        assert!((0..39).all(|_| !wizard.count()));
        assert!(wizard.count());
        assert!(!wizard.count());
        assert_eq!(wizard.refill, None);
    }

    #[test]
    fn a_wizard_who_comes_back_with_his_last_offer_used_up_refills_forty_ticks_later() {
        for last in [None, Some((0, 7)), Some((6, 7))] {
            assert!(Traded::stuck(1, last).is_none(), "{last:?}");
        }
        let mut wizard = Traded::stuck(1, Some((7, 7))).unwrap();
        // Each tick looks at his trades first: there are none, and the time goes on.
        for _ in 0..39 {
            wizard.note(&[]);
            assert!(!wizard.count());
        }
        assert!(wizard.count());
    }

    #[test]
    fn only_a_wizard_without_experience_needs_help() {
        assert!(would_lose_it(WIZARD, 0));
        assert!(!would_lose_it(WIZARD, 1));
        assert!(!would_lose_it(WIZARD, 70));
        assert!(!would_lose_it("minecraft:farmer", 0));
        assert!(!would_lose_it("minecraft:none", 0));
    }
}
