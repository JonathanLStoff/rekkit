//! Forestry's apiarist and arborist (`VillageHandlerApiculture`, `VillageHandlerArboriculture`).
//!
//! Trade data cannot give an item with components, so the offers are all made here.
//! shortcut: the original spawned these villagers in its village houses; here they take a job
//! site (the apiary, the arboriculture chest), when village generation can place mod villagers.
//! shortcut: the offers appear on the first interaction, not on the engine's offer roll,
//! until a trade can carry components.

use super::bees::bee_item;
use super::trees::tree_item;
use fo::bees::{Bee, Caste};
use fo::trees::{SPECIES, Tree};
use mod_api::*;
use rekkit_hooks::{Game, Stack};

const APIARIST: &str = "forestry:apiarist";
const ARBORIST: &str = "forestry:arborist";
/// Trades before an offer is out of stock, as 1.7.10's `MerchantRecipe`.
const USES: i32 = 7;
const COMBS: [&str; 15] = [
    "honey",
    "cocoa",
    "simmering",
    "stringy",
    "frozen",
    "dripping",
    "silky",
    "parched",
    "mysterious",
    "powdery",
    "wheaten",
    "mossy",
    "mellow",
    "darkened",
    "omega",
];
const WOODS: [&str; 29] = [
    "larch",
    "teak",
    "acacia",
    "lime",
    "chestnut",
    "wenge",
    "baobab",
    "sequoia",
    "kapok",
    "ebony",
    "mahogany",
    "balsa",
    "willow",
    "walnut",
    "greenheart",
    "cherry",
    "mahoe",
    "poplar",
    "palm",
    "papaya",
    "pine",
    "plum",
    "maple",
    "citrus",
    "giganteum",
    "ipe",
    "padauk",
    "cocobolo",
    "zebrawood",
];

pub fn professions(professions: &mut dyn VillagerProfessions) {
    for (id, block) in [
        (APIARIST, "forestry:apiary"),
        (ARBORIST, "forestry:arboriculture_chest"),
    ] {
        let poi = PoiKey(Identifier::parse(id).expect("a valid id"));
        professions.register(ProfessionDefinition {
            key: ProfessionKey(poi.0.clone()),
            workstations: vec![ProfessionWorkstation {
                poi: poi.clone(),
                block: Identifier::parse(block).expect("a valid id"),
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
}

fn item(id: &str, count: u32) -> Stack {
    Stack {
        item: id.into(),
        count,
        damage: 0,
        extra: None,
    }
}

fn emeralds(count: u32) -> Stack {
    item("minecraft:emerald", count)
}

/// (first payment, second payment, result)
type Trade = (Stack, Option<Stack>, Option<Stack>);

fn apiarist(game: &Game, pick: usize) -> Vec<Trade> {
    let bee = |caste, uid: &str| {
        super::engine_stack(game, &bee_item(caste, &Bee::of(uid))).map(|s| game.stack(&s))
    };
    let princess = || item("forestry:bee_princess_ge", 1);
    let comb = format!("forestry:{}_comb", COMBS[pick % COMBS.len()]);
    let mut trades = vec![
        (princess(), None, Some(emeralds(1))),
        (item("minecraft:wheat", 2), None, Some(item(&comb, 1))),
    ];
    for log in ["oak", "spruce", "birch", "jungle"] {
        let logs = item(&format!("minecraft:{log}_log"), 24);
        trades.push((logs, None, Some(item("forestry:apiary", 1))));
    }
    trades.push((emeralds(1), None, Some(item("forestry:frame_proven", 6))));
    for (price, species) in [
        (emeralds(12), "speciesMonastic"),
        (item("minecraft:ender_eye", 16), "speciesEnded"),
    ] {
        trades.push((price, Some(princess()), bee(Caste::Drone, species)));
    }
    for species in [
        "speciesForest",
        "speciesMeadows",
        "speciesModest",
        "speciesTropical",
        "speciesWintry",
        "speciesMarshy",
    ] {
        trades.push((
            item("forestry:propolis", 1),
            Some(item("forestry:bee_drone_ge", 4)),
            bee(Caste::Drone, species),
        ));
    }
    trades
}

fn arborist(pick: usize) -> Vec<Trade> {
    let tree = Tree::of(SPECIES[pick % SPECIES.len()].uid);
    let planks = format!("forestry:{}_planks", WOODS[pick % WOODS.len()]);
    vec![
        (
            emeralds(8),
            None,
            Some(tree_item("forestry:sapling", &tree, 1)),
        ),
        (emeralds(2), None, Some(item("forestry:grafter_proven", 1))),
        (emeralds(1), None, Some(item(&planks, 32))),
    ]
}

/// Gives a Forestry villager its offers before its trading screen opens.
pub fn interact(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) {
    if event.kind != "minecraft:villager" {
        return;
    }
    let Some(merchant) = event.entity_ref(&*host).and_then(|e| host.merchant(e)) else {
        return;
    };
    // The one offer only this mod can make marks a villager that has them already.
    let (profession, marker) = match merchant.profession(&*host).as_deref() {
        Some(APIARIST) => (APIARIST, "forestry:bee_drone_ge"),
        Some(ARBORIST) => (ARBORIST, "forestry:sapling"),
        _ => return,
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let offers = merchant.offers(&*game.host).unwrap_or_default();
    if offers.iter().any(|o| game.stack(&o.result).item == marker) {
        return;
    }
    let pick = event.entity as u32 as usize;
    let trades = if profession == APIARIST {
        apiarist(&game, pick)
    } else {
        arborist(pick)
    };
    let offers: Vec<MerchantOffer> = trades
        .into_iter()
        .filter_map(|(a, b, result)| {
            let b = match b {
                Some(b) => Some(ItemCost::new(game.engine(&b)?)),
                None => None,
            };
            let a = ItemCost::new(game.engine(&a)?);
            let result = game.engine(&result?)?;
            Some(MerchantOffer::new(a, b, result, USES, 1, 0.05))
        })
        .collect();
    for offer in offers {
        if let Err(error) = merchant.add_offer(game.host, offer) {
            log::error!("{profession} trade: {error:?}");
        }
    }
}
