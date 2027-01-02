use mod_api::*;
use ox::base::config::settings;

const PROFESSION: &str = "openblocks:radio";
const WORKPLACE: &str = "openblocks:radio";
const JUKEBOX: &str = "minecraft:jukebox";
const NOTE_BLOCK: &str = "minecraft:note_block";
const EMERALD: &str = "minecraft:emerald";

const USES: i32 = 7;
const VILLAGER_XP: i32 = 1;

const LEVELS: i32 = 5;

static SERVED: AttachmentType<i32> = AttachmentType {
    namespace: "openblocks",
    name: "radio_villager",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |&levels| {
            let mut saved = Compound::new();
            saved.insert("Levels".into(), Tag::Int(levels));
            Ok(saved)
        },
        decode: |saved| match saved.get(&"Levels".into()) {
            Some(&Tag::Int(levels)) => Ok(levels),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

fn is_on(villager_id: i32) -> bool {
    villager_id > 0
}

pub fn register_villager_professions(event: &mut RegisterVillagerProfessionsEvent<'_>) {
    if !is_on(settings().radio.radio_villager_id) {
        return;
    }
    let (Ok(profession), Ok(workplace), Ok(jukebox)) = (
        Identifier::parse(PROFESSION),
        Identifier::parse(WORKPLACE),
        Identifier::parse(JUKEBOX),
    ) else {
        return;
    };
    let workplace = PoiKey(workplace);
    event.professions.register(ProfessionDefinition {
        key: ProfessionKey(profession),
        workstations: vec![ProfessionWorkstation {
            poi: workplace.clone(),
            block: jukebox,
            properties: Vec::new(),
        }],
        held_poi: vec![workplace.clone()],
        acquirable_poi: vec![workplace],
        requested_items: Vec::new(),
        secondary_blocks: Vec::new(),
        work_sound: None,
        trades: Vec::new(),
    });
}

pub fn entity_interact(host: HostSide<'_>, event: &EntityInteractEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    if event.kind != "minecraft:villager" {
        return;
    }
    let Some(entity) = host.entity(event.entity as u32) else {
        return;
    };
    let Some(merchant) = host.merchant(entity) else {
        return;
    };
    if merchant.profession(host).as_deref() != Some(PROFESSION) {
        return;
    }
    let (Some(level), Some(offers)) = (merchant.level(host), merchant.offers(host)) else {
        return;
    };
    let holder = Holder::Entity(entity.id());
    let served = SERVED
        .get_existing(host.attachments(), holder)
        .unwrap_or_default();
    let level = level.clamp(1, LEVELS);
    let due = due(served, offers.is_empty(), level);
    if due > 0 {
        let records = if settings().radio.radio_villager_sells_records {
            records(host)
        } else {
            Vec::new()
        };
        for _ in 0..due {
            if !serve(host, entity, merchant, &records) {
                return;
            }
        }
    }
    if served != Some(level)
        && let Err(problem) = SERVED.set(host.attachments(), holder, level)
    {
        log::error!("the levels of a {PROFESSION} are not kept: {problem:?}");
    }
}

fn due(served: Option<i32>, has_no_offers: bool, level: i32) -> i32 {
    match served {
        _ if has_no_offers => level,
        Some(served) => (level - served).max(0),
        None => 0,
    }
}

fn serve(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    merchant: MerchantRef,
    records: &[ItemStack],
) -> bool {
    let Some(level) = entity.level(host) else {
        return false;
    };
    let Some(drawn) = level.with_random(host, |random| draw_one(records.len(), random)) else {
        return false;
    };
    let sold = match drawn.sold {
        Sold::Record(at) => records.get(at).cloned(),
        Sold::NoteBlock => stack(host, NOTE_BLOCK, 1),
        Sold::Jukebox => stack(host, JUKEBOX, 1),
    };
    let (Some(sold), Some(price)) = (sold, stack(host, EMERALD, drawn.emeralds)) else {
        return false;
    };
    let known = merchant.offers(host).unwrap_or_default();
    let known = known
        .iter()
        .zip(0..)
        .find(|(offer, _)| offer.result.same_item(&sold))
        .map(|(offer, at)| (at, offer.base_cost_a.stack.count()));
    let place = place(known, price.count());
    let mut offer = MerchantOffer::new(ItemCost::new(price), None, sold, USES, VILLAGER_XP, 0.0);
    offer.reward_exp = false;
    let done = match place {
        Place::New => merchant.add_offer(host, offer),
        Place::Instead(at) => merchant.set_offer(host, at, offer),
        Place::Nowhere => return true,
    };
    if !matches!(done, Ok(true)) {
        log::error!("an offer of {PROFESSION} is refused: {done:?}");
    }
    matches!(done, Ok(true))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    New,
    Instead(u32),
    Nowhere,
}

fn place(known: Option<(u32, u32)>, emeralds: u32) -> Place {
    match known {
        None => Place::New,
        Some((at, price)) if emeralds < price => Place::Instead(at),
        Some(_) => Place::Nowhere,
    }
}

fn records(host: &dyn ServerHost) -> Vec<ItemStack> {
    host.item_keys()
        .into_iter()
        .map(ItemStack::of)
        .filter(|stack| host.jukebox_song(stack).is_some())
        .collect()
}

fn stack(host: &dyn ServerHost, id: &str, count: i32) -> Option<ItemStack> {
    let mut stack = ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?);
    stack.set_count(count.try_into().ok()?).ok()?;
    Some(stack)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sold {
    Record(usize),
    NoteBlock,
    Jukebox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Offer {
    emeralds: i32,
    sold: Sold,
}

trait Rolls {
    fn float(&mut self) -> f32;
    fn below(&mut self, bound: i32) -> i32;
}

impl Rolls for LegacyRandom {
    fn float(&mut self) -> f32 {
        self.next_float()
    }

    fn below(&mut self, bound: i32) -> i32 {
        self.next_int_bound(bound).unwrap_or(0)
    }
}

fn draw_one(records: usize, rolls: &mut impl Rolls) -> Offer {
    let offers = draw(records, rolls);
    offers[rolls.below(offers.len() as i32) as usize]
}

fn draw(records: usize, rolls: &mut impl Rolls) -> Vec<Offer> {
    let mut offers = Vec::new();
    for at in 0..records {
        if rolls.float() < 0.01 {
            offers.push(Offer {
                emeralds: 7 + rolls.below(8),
                sold: Sold::Record(at),
            });
        }
    }
    if rolls.float() > 0.5 {
        offers.push(Offer {
            emeralds: 1 + rolls.below(1),
            sold: Sold::NoteBlock,
        });
    }
    if rolls.float() > 0.25 || offers.is_empty() {
        offers.push(Offer {
            emeralds: 3 + rolls.below(4),
            sold: Sold::Jukebox,
        });
    }
    offers
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed<'a>(&'a [f32]);

    impl Rolls for Fixed<'_> {
        fn float(&mut self) -> f32 {
            let (&first, rest) = self.0.split_first().expect("one more chance than expected");
            self.0 = rest;
            first
        }

        fn below(&mut self, bound: i32) -> i32 {
            bound - 1
        }
    }

    fn drawn(records: usize, chances: &[f32]) -> Vec<(i32, Sold)> {
        let mut rolls = Fixed(chances);
        let offers = draw(records, &mut rolls);
        assert!(rolls.0.is_empty(), "chances left over");
        offers.iter().map(|o| (o.emeralds, o.sold)).collect()
    }

    #[test]
    fn a_record_is_offered_below_one_in_a_hundred() {
        assert_eq!(
            drawn(3, &[0.01, 0.009, 0.5, 0.5, 0.25]),
            [(14, Sold::Record(1))]
        );
    }

    #[test]
    fn note_block_and_jukebox_are_offered_above_their_chances() {
        assert_eq!(
            drawn(0, &[0.51, 0.26]),
            [(1, Sold::NoteBlock), (6, Sold::Jukebox)]
        );
        assert_eq!(drawn(0, &[0.51, 0.25]), [(1, Sold::NoteBlock)]);
    }

    #[test]
    fn a_merchant_with_nothing_else_sells_a_jukebox() {
        assert_eq!(drawn(0, &[0.5, 0.0]), [(6, Sold::Jukebox)]);
    }

    #[test]
    fn a_level_gets_one_offer_of_its_list() {
        let mut rolls = Fixed(&[0.0, 0.6, 0.5]);
        let last = draw_one(1, &mut rolls);
        assert_eq!((last.emeralds, last.sold), (6, Sold::Jukebox));

        let mut random = LegacyRandom::new(1);
        let mut kinds = [0; 2];
        for _ in 0..10_000 {
            kinds[usize::from(draw_one(0, &mut random).sold == Sold::Jukebox)] += 1;
        }
        assert!((2_900..3_400).contains(&kinds[0]), "{kinds:?}");
    }

    #[test]
    fn each_level_is_served_once() {
        assert_eq!(due(None, true, 1), 1);
        assert_eq!(due(Some(1), false, 1), 0);
        assert_eq!(due(Some(1), false, 2), 1);
        assert_eq!(due(Some(1), false, 4), 3);
        assert_eq!(due(Some(3), false, 1), 0);
        assert_eq!(due(Some(2), true, 2), 2);
        assert_eq!(due(None, false, 3), 0);
    }

    #[test]
    fn a_thing_is_sold_once_and_at_the_lower_price() {
        assert_eq!(place(None, 5), Place::New);
        assert_eq!(place(Some((1, 5)), 4), Place::Instead(1));
        assert_eq!(place(Some((1, 5)), 5), Place::Nowhere);
    }

    #[test]
    fn the_levels_served_are_saved() {
        let codec = SERVED.codec.as_ref().unwrap();
        let saved = (codec.encode)(&3).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), 3);
        assert!((codec.decode)(&Compound::new()).is_err());
    }

    #[test]
    fn prices_stay_in_their_ranges() {
        let mut random = LegacyRandom::new(1);
        let mut seen = [(i32::MAX, 0); 3];
        for _ in 0..20_000 {
            for offer in draw(5, &mut random) {
                let kind = match offer.sold {
                    Sold::Record(_) => 0,
                    Sold::NoteBlock => 1,
                    Sold::Jukebox => 2,
                };
                let (low, high) = seen[kind];
                seen[kind] = (low.min(offer.emeralds), high.max(offer.emeralds));
            }
        }
        assert_eq!(seen, [(7, 14), (1, 1), (3, 6)]);
    }

    #[test]
    fn minus_one_turns_the_merchant_off() {
        assert!(is_on(6156));
        assert!(!is_on(-1));
        assert!(!is_on(0));
    }
}
