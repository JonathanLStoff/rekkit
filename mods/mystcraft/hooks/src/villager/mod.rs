use crate::items::page::KEY as SYMBOL_KEY;
use crate::worldgen::library::{chance, mix};
use ex::symbols;
use mod_api::*;
use rekkit_hooks::{Game, Stack, component_text};

pub mod archivist;

const PROFESSION: &str = "mystcraft:archivist";
const USES: i32 = 12;
const CUSTOM_DATA: &str = "minecraft:custom_data";
const STORED: &str = "minecraft:stored_enchantments";
const ENCHANTMENTS: &[(&str, i32)] = &[
    ("minecraft:protection", 4),
    ("minecraft:fire_protection", 4),
    ("minecraft:feather_falling", 4),
    ("minecraft:blast_protection", 4),
    ("minecraft:projectile_protection", 4),
    ("minecraft:respiration", 3),
    ("minecraft:aqua_affinity", 1),
    ("minecraft:thorns", 3),
    ("minecraft:depth_strider", 3),
    ("minecraft:frost_walker", 2),
    ("minecraft:soul_speed", 3),
    ("minecraft:swift_sneak", 3),
    ("minecraft:sharpness", 5),
    ("minecraft:smite", 5),
    ("minecraft:bane_of_arthropods", 5),
    ("minecraft:knockback", 2),
    ("minecraft:fire_aspect", 2),
    ("minecraft:looting", 3),
    ("minecraft:sweeping_edge", 3),
    ("minecraft:efficiency", 5),
    ("minecraft:silk_touch", 1),
    ("minecraft:unbreaking", 3),
    ("minecraft:fortune", 3),
    ("minecraft:power", 5),
    ("minecraft:punch", 2),
    ("minecraft:flame", 1),
    ("minecraft:infinity", 1),
    ("minecraft:luck_of_the_sea", 3),
    ("minecraft:lure", 3),
    ("minecraft:loyalty", 3),
    ("minecraft:impaling", 5),
    ("minecraft:riptide", 3),
    ("minecraft:channeling", 1),
    ("minecraft:multishot", 1),
    ("minecraft:quick_charge", 3),
    ("minecraft:piercing", 4),
    ("minecraft:mending", 1),
    ("minecraft:vanishing_curse", 1),
    ("minecraft:binding_curse", 1),
];

type Trade = (Stack, Option<Stack>, Stack);

pub fn professions(professions: &mut dyn VillagerProfessions) {
    let poi = PoiKey(Identifier::parse(PROFESSION).expect("a valid id"));
    professions.register(ProfessionDefinition {
        key: ProfessionKey(poi.0.clone()),
        workstations: vec![ProfessionWorkstation {
            poi: poi.clone(),
            block: Identifier::parse("mystcraft:lectern").expect("a valid id"),
            properties: Vec::new(),
        }],
        held_poi: vec![poi.clone()],
        acquirable_poi: vec![poi],
        requested_items: Vec::new(),
        secondary_blocks: Vec::new(),
        work_sound: None,
        trades: Vec::new(),
    });
}

pub fn interact(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) {
    if event.kind != "minecraft:villager" {
        return;
    }
    let Some(merchant) = event.entity_ref(&*host).and_then(|e| host.merchant(e)) else {
        return;
    };
    if merchant.profession(&*host).as_deref() != Some(PROFESSION) {
        return;
    }
    if !merchant.offers(&*host).unwrap_or_default().is_empty() {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let seed = event.entity as u32 as i64;
    let offers: Vec<MerchantOffer> = trades(seed)
        .into_iter()
        .filter_map(|(a, b, result)| {
            let b = match b {
                Some(b) => Some(ItemCost::new(game.engine(&b)?)),
                None => None,
            };
            let a = ItemCost::new(game.engine(&a)?);
            let result = game.engine(&result)?;
            Some(MerchantOffer::new(a, b, result, USES, 1, 0.05))
        })
        .collect();
    for offer in offers {
        if let Err(error) = merchant.add_offer(game.host, offer) {
            log::error!("{PROFESSION} trade: {error:?}");
        }
    }
}

fn trades(seed: i64) -> Vec<Trade> {
    let mut trades: Vec<Trade> = symbols::all()
        .filter(|symbol| symbol.rarity > 0.0)
        .map(|symbol| {
            let rarity = symbol.rarity.clamp(0.0, 1.0);
            let price = ((65.0 - 64.0 * rarity) as u32).max(1);
            (
                item("minecraft:emerald", price),
                None,
                page(Some(symbol.id)),
            )
        })
        .collect();
    trades.push((
        item("minecraft:emerald", 1),
        None,
        item("mystcraft:page", 1),
    ));
    if chance(seed, 20) < 0.8 {
        trades.push((
            item("minecraft:emerald", 1),
            None,
            item("minecraft:paper", 24),
        ));
    }
    if chance(seed, 22) < 0.8 {
        trades.push((
            item("minecraft:emerald", 2),
            None,
            item("minecraft:book", 1),
        ));
    }
    for i in 0..4u64 {
        let (name, max) =
            ENCHANTMENTS[(mix(seed, 30 + i * 4) % ENCHANTMENTS.len() as u64) as usize];
        let level = 1 + (mix(seed, 31 + i * 4) % max as u64) as i32;
        let n = (mix(seed, 32 + i * 4) % (5 + 10 * level as u64)) as u32;
        let price = 2 + n + 3 * level as u32;
        trades.push((
            item("minecraft:book", 1),
            Some(item("minecraft:emerald", price)),
            enchanted(name, level),
        ));
    }
    trades
}

fn item(id: &str, count: u32) -> Stack {
    Stack {
        item: id.into(),
        count,
        damage: 0,
        extra: None,
    }
}

fn page(symbol: Option<&str>) -> Stack {
    let mut stack = item("mystcraft:page", 1);
    if let Some(id) = symbol {
        let mut custom = Compound::default();
        custom.insert(SYMBOL_KEY.into(), Tag::String(id.into()));
        let mut all = Compound::default();
        all.insert(CUSTOM_DATA.into(), Tag::Compound(custom));
        stack.extra = component_text::write(&all);
    }
    stack
}

fn enchanted(name: &str, level: i32) -> Stack {
    let mut levels = Compound::default();
    levels.insert(name.into(), Tag::Int(level));
    let mut stored = Compound::default();
    stored.insert("levels".into(), Tag::Compound(levels));
    let mut all = Compound::default();
    all.insert(STORED.into(), Tag::Compound(stored));
    Stack {
        item: "minecraft:enchanted_book".into(),
        count: 1,
        damage: 0,
        extra: component_text::write(&all),
    }
}
