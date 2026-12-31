use mod_api::*;
use rekkit_hooks::{Game, Stack};
use std::time::{SystemTime, UNIX_EPOCH};

const BAGS: [(&str, usize); 3] = [
    ("thaumrust_4:common_treasure_bag", 0),
    ("thaumrust_4:uncommon_treasure_bag", 1),
    ("thaumrust_4:rare_treasure_bag", 2),
];

const TIERS: [&[(&str, u32)]; 3] = [
    &[
        ("", 40),
        ("minecraft:iron_nugget", 20),
        ("minecraft:coal", 15),
        ("minecraft:bone", 10),
        ("minecraft:string", 10),
        ("minecraft:paper", 5),
    ],
    &[
        ("", 30),
        ("minecraft:gold_nugget", 15),
        ("minecraft:redstone", 15),
        ("minecraft:iron_ingot", 15),
        ("minecraft:glowstone_dust", 10),
        ("minecraft:quartz", 10),
        ("minecraft:emerald", 5),
    ],
    &[
        ("", 20),
        ("minecraft:diamond", 10),
        ("minecraft:gold_ingot", 15),
        ("minecraft:emerald", 15),
        ("minecraft:lapis_lazuli", 15),
        ("minecraft:ender_pearl", 10),
        ("minecraft:glowstone_dust", 15),
    ],
];

struct Dice(u64);

impl Dice {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |time| time.as_nanos() as u64);
        Self(seed | 1)
    }

    fn below(&mut self, bound: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % u64::from(bound.max(1))) as u32
    }
}

fn pick(dice: &mut Dice, tier: &[(&'static str, u32)]) -> &'static str {
    let total: u32 = tier.iter().map(|(_, weight)| weight).sum();
    let mut at = dice.below(total);
    for (name, weight) in tier {
        if at < *weight {
            return name;
        }
        at -= weight;
    }
    ""
}

fn open(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    if !matches!(event.hand, Hand::Main) {
        return None;
    }
    let id = event.stack.item().id(&*host);
    let tier = BAGS.iter().find(|(bag, _)| *bag == id)?.1;
    let mut game = Game::new(host)?.with_player(event.player, None);
    if !game.consume_held() {
        return None;
    }
    let mut dice = Dice::new();
    for _ in 0..8 + dice.below(5) {
        let name = pick(&mut dice, TIERS[tier]);
        if !name.is_empty() {
            game.give(&Stack {
                item: name.into(),
                count: 1,
                damage: 0,
                extra: None,
            });
        }
    }
    Some(InteractionResult::Success)
}

pub fn register(r: &mut dyn Registrar) {
    for (id, _) in BAGS {
        let item = r.item_key(id);
        r.item_part(item, Bag);
    }
}

struct Bag;

#[mod_api::horizon_part]
impl ItemPart for Bag {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        open(host, event)
    }
}
