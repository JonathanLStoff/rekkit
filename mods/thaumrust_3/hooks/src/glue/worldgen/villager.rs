use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tc::worldgen::wizard_trades::{
    Items, MAX_USES, REFILL_AFTER, items, more_uses, next_offer, refills,
};

pub const WIZARD: &str = "thaumrust_3:wizard";
const VILLAGER: &str = "minecraft:villager";

const LEVELS: i32 = 5;

const TRADE_XP: i32 = 1;

static ITEMS: OnceLock<HashMap<&'static str, ItemKey>> = OnceLock::new();

static TRADED: Mutex<Vec<Traded>> = Mutex::new(Vec::new());

const REGENERATION: i32 = 200;

const UNSEEN: Duration = Duration::from_secs(10);

struct Traded {
    id: u32,

    seen: Instant,

    offers: Vec<Items>,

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

    fn stuck(id: u32, last: Option<(i32, i32)>) -> Option<Self> {
        let (uses, max_uses) = last?;
        (uses >= max_uses).then(|| Self {
            refill: Some(REFILL_AFTER),
            ..Self::new(id)
        })
    }

    fn note(&mut self, held: &[Items]) {
        if refills(held, &std::mem::take(&mut self.offers)) {
            self.refill = Some(REFILL_AFTER);
        }
    }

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

fn wait(villager: Traded) {
    let mut traded = traded_with();
    if let Some(known) = traded.iter_mut().find(|it| it.id == villager.id) {
        known.offers.extend(villager.offers);
        known.refill = known.refill.or(villager.refill);
    } else {
        traded.push(villager);
    }
}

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

fn would_lose_it(profession: &str, xp: i32) -> bool {
    profession == WIZARD && xp == 0
}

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

    if merchant.profession(host).as_deref() == Some(WIZARD) {
        let offers = merchant.offers(host).unwrap_or_default();
        let last = offers.last().map(|offer| (offer.uses, offer.max_uses));
        if let Some(villager) = Traded::stuck(event.entity, last) {
            wait(villager);
        }
    }
}

pub fn met(host: &mut HostSide<'_>, event: &EntityInteractEvent<'_>) {
    if event.kind == VILLAGER
        && let HostSide::Server(host) = host
    {
        settle(&mut **host, event.entity.cast_unsigned());
    }
}

pub fn traded(host: &dyn ServerHost, event: &TradeWithVillagerEvent<'_>) {
    if event.kind == VILLAGER {
        let mut villager = Traded::new(event.merchant);
        villager.offers.push(items_of(host, event.offer));
        wait(villager);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let waiting = std::mem::take(&mut *traded_with());
    for mut villager in waiting {
        let merchant = host.entity(villager.id).and_then(|it| host.merchant(it));
        let Some(merchant) = merchant else {
            if villager.seen.elapsed() < UNSEEN {
                wait(villager);
            }
            continue;
        };
        if merchant.profession(host).as_deref() != Some(WIZARD) {
            continue;
        }
        villager.seen = Instant::now();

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

pub fn stopped() {
    traded_with().clear();
}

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

    if !merchant.set_xp(host, xp) {
        return false;
    }
    let level = merchant.level(host).unwrap_or(1).clamp(1, LEVELS) as usize;
    let mut held = held(host, &offers);
    while held.len() < level && add_offer(host, merchant, &mut held) {}
    true
}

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

pub fn spawn_wizard(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<EntityRef> {
    let entity = level.spawn_mob(host, VILLAGER, at, SpawnReason::Structure)?;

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
