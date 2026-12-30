//! What an anvil makes of a tool and a modifier, by the game's rules of today
//! (`AnvilMenu.createResult`) for a player in survival who types no name.

/// From so many levels on an anvil refuses.
const TOO_EXPENSIVE: i64 = 40;
/// What joining two worn tools costs, in levels.
const JOINING: i64 = 2;

/// An enchantment's id and level.
pub type Levels = Vec<(String, u32)>;

/// How worn a thing is, and what it bears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wear {
    pub damage: u32,
    pub most: u32,
}

/// One of the two things in the anvil.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub count: u32,
    /// None for what does not wear.
    pub wear: Option<Wear>,
    /// The levels earlier work adds (`repair_cost`).
    pub prior: u32,
    /// Its own; those it stores for an enchanted book.
    pub enchantments: Levels,
}

/// What the modifier is to the tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bond {
    /// It is the material the tool is mended with.
    pub mends: bool,
    pub same_item: bool,
    /// It gives the enchantments it stores.
    pub is_book: bool,
}

/// What the world knows of enchantments.
pub trait Enchanting {
    /// The highest level and the anvil's price of one; None for one that is not known.
    fn facts(&self, id: &str) -> Option<(u32, u32)>;
    /// Whether the tool may have it; an enchanted book may have every one.
    fn fits(&self, id: &str) -> bool;
    fn compatible(&self, a: &str, b: &str) -> bool;
}

/// How the tool comes out, and what it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    /// None for what does not wear.
    pub damage: Option<u32>,
    pub prior: u32,
    pub enchantments: Levels,
    pub levels: u32,
    /// How many modifiers are used up; 0 is the whole stack.
    pub used: u32,
}

/// None where the anvil makes nothing.
pub fn anvil_result(
    tool: &Piece,
    modifier: Option<(&Piece, Bond)>,
    world: &impl Enchanting,
) -> Option<Made> {
    // Without a name to give, an anvil does nothing with the tool alone.
    let (modifier, bond) = modifier?;
    let mut made = Made {
        damage: tool.wear.map(|wear| wear.damage),
        prior: tool.prior,
        enchantments: tool.enchantments.clone(),
        levels: 0,
        used: 0,
    };
    let price = match tool.wear {
        Some(wear) if bond.mends => {
            let (damage, used) = mend(wear, modifier.count)?;
            made.damage = Some(damage);
            made.used = used;
            i64::from(used)
        }
        wear => {
            if !bond.is_book && !(bond.same_item && wear.is_some()) {
                return None;
            }
            let mut price = 0;
            if let (Some(own), Some(other), false) = (wear, modifier.wear, bond.is_book) {
                let damage = joined(own, other);
                if damage < own.damage {
                    made.damage = Some(damage);
                    price += JOINING;
                }
            }
            let enchantments = &mut made.enchantments;
            price + enchant(enchantments, tool.count, modifier, bond.is_book, world)?
        }
    };
    if price <= 0 {
        return None;
    }
    let levels = i64::from(tool.prior) + i64::from(modifier.prior) + price;
    if levels >= TOO_EXPENSIVE {
        return None;
    }
    made.levels = u32::try_from(levels).ok()?;
    let prior = tool.prior.max(modifier.prior);
    made.prior = prior
        .saturating_mul(2)
        .saturating_add(1)
        .min(i32::MAX as u32);
    Some(made)
}

/// Each material takes away a quarter of what the tool bears: the damage left, and how many of
/// `materials` went. None for a tool that is whole.
fn mend(wear: Wear, materials: u32) -> Option<(u32, u32)> {
    let quarter = |damage: u32| damage.min(wear.most / 4);
    let (mut damage, mut used) = (wear.damage, 0);
    while used < materials && quarter(damage) > 0 {
        damage -= quarter(damage);
        used += 1;
    }
    (used > 0).then_some((damage, used))
}

/// The damage of two of a kind made one: what both still bear, and 12 of 100 more.
fn joined(own: Wear, other: Wear) -> u32 {
    let left = |wear: Wear| u64::from(wear.most.saturating_sub(wear.damage));
    let bears = left(own) + left(other) + u64::from(own.most) * 12 / 100;
    let damage = u64::from(own.most).saturating_sub(bears);
    u32::try_from(damage).unwrap_or(own.most)
}

/// Puts the modifier's enchantments to `own` and says the price; None where none of them can.
fn enchant(
    own: &mut Levels,
    count: u32,
    modifier: &Piece,
    is_book: bool,
    world: &impl Enchanting,
) -> Option<i64> {
    let (mut price, mut some, mut refused) = (0, false, false);
    for (id, level) in &modifier.enchantments {
        let Some((most, cost)) = world.facts(id) else {
            continue;
        };
        let at = own.iter().position(|(other, _)| other == id);
        let now = at.map_or(0, |at| own[at].1);
        let level = if now == *level {
            level + 1
        } else {
            now.max(*level)
        };
        let against = own
            .iter()
            .filter(|(other, _)| other != id && !world.compatible(id, other))
            .count();
        // Each one it cannot stand beside costs a level, whether anything comes of it or not.
        price += against as i64;
        if against > 0 || !world.fits(id) {
            refused = true;
            continue;
        }
        some = true;
        let level = level.min(most);
        match at {
            Some(at) => own[at].1 = level,
            None => own.push((id.clone(), level)),
        }
        let cost = if is_book { (cost / 2).max(1) } else { cost };
        price += i64::from(cost) * i64::from(level);
        if count > 1 {
            price = TOO_EXPENSIVE;
        }
    }
    (some || !refused).then_some(price)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sword's: today's highest levels and prices.
    struct Sword;

    impl Enchanting for Sword {
        fn facts(&self, id: &str) -> Option<(u32, u32)> {
            Some(match id {
                "sharpness" => (5, 1),
                "smite" => (5, 2),
                "unbreaking" => (3, 2),
                "mending" => (1, 4),
                "protection" => (4, 1),
                _ => return None,
            })
        }

        fn fits(&self, id: &str) -> bool {
            id != "protection"
        }

        fn compatible(&self, a: &str, b: &str) -> bool {
            !matches!((a, b), ("sharpness", "smite") | ("smite", "sharpness"))
        }
    }

    const MATERIAL: Bond = Bond {
        mends: true,
        same_item: false,
        is_book: false,
    };
    const SAME: Bond = Bond {
        mends: false,
        same_item: true,
        is_book: false,
    };
    const BOOK: Bond = Bond {
        mends: false,
        same_item: false,
        is_book: true,
    };

    /// A diamond tool.
    fn tool(damage: u32, enchantments: &[(&str, u32)]) -> Piece {
        Piece {
            count: 1,
            wear: Some(Wear { damage, most: 1561 }),
            prior: 0,
            enchantments: levels(enchantments),
        }
    }

    fn levels(of: &[(&str, u32)]) -> Levels {
        of.iter()
            .map(|(id, level)| (id.to_string(), *level))
            .collect()
    }

    fn book(enchantments: &[(&str, u32)]) -> Piece {
        Piece {
            count: 1,
            enchantments: levels(enchantments),
            ..Piece::default()
        }
    }

    fn diamonds(count: u32) -> Piece {
        Piece {
            count,
            ..Piece::default()
        }
    }

    fn make(tool: &Piece, modifier: &Piece, bond: Bond) -> Option<Made> {
        anvil_result(tool, Some((modifier, bond)), &Sword)
    }

    #[test]
    fn a_material_mends_a_quarter_for_a_level() {
        let made = make(&tool(1000, &[]), &diamonds(1), MATERIAL).unwrap();
        assert_eq!((made.damage, made.levels, made.used), (Some(610), 1, 1));
        assert_eq!(made.prior, 1);
    }

    #[test]
    fn a_stack_of_material_uses_only_what_is_needed() {
        let made = make(&tool(1000, &[]), &diamonds(64), MATERIAL).unwrap();
        assert_eq!((made.damage, made.levels, made.used), (Some(0), 3, 3));
        // The last one mends what is left, however little.
        let made = make(&tool(391, &[]), &diamonds(64), MATERIAL).unwrap();
        assert_eq!((made.damage, made.used), (Some(0), 2));
    }

    #[test]
    fn a_whole_tool_takes_no_material() {
        assert_eq!(make(&tool(0, &[]), &diamonds(4), MATERIAL), None);
        assert_eq!(make(&tool(5, &[]), &diamonds(0), MATERIAL), None);
    }

    #[test]
    fn prior_work_is_paid_and_grows() {
        let mut worn = tool(1500, &[]);
        let mut paid = Vec::new();
        while let Some(made) = make(&worn, &diamonds(1), MATERIAL) {
            paid.push(made.levels);
            worn.prior = made.prior;
        }
        assert_eq!(paid, [1, 2, 4, 8, 16, 32]);
        assert_eq!(worn.prior, 63);
        // Of the two the greater one counts for the next time, both for this one.
        let (mut own, mut other) = (tool(900, &[]), tool(900, &[]));
        (own.prior, other.prior) = (3, 7);
        let made = make(&own, &other, SAME).unwrap();
        assert_eq!((made.levels, made.prior), (12, 15));
    }

    #[test]
    fn thirty_nine_levels_are_the_most() {
        let mut worn = tool(1000, &[]);
        worn.prior = 38;
        assert_eq!(make(&worn, &diamonds(1), MATERIAL).unwrap().levels, 39);
        worn.prior = 39;
        assert_eq!(make(&worn, &diamonds(1), MATERIAL), None);
        worn.prior = i32::MAX as u32;
        assert_eq!(make(&worn, &diamonds(1), MATERIAL), None);
    }

    #[test]
    fn two_tools_bear_what_both_did_and_a_little_more() {
        let made = make(&tool(1000, &[]), &tool(1200, &[]), SAME).unwrap();
        // 561 and 361 left, and 187 more.
        assert_eq!((made.damage, made.levels), (Some(452), 2));
        assert_eq!(made.used, 0);
        let made = make(&tool(100, &[]), &tool(100, &[]), SAME).unwrap();
        assert_eq!(made.damage, Some(0));
        // Two whole ones without enchantments are left alone.
        assert_eq!(make(&tool(0, &[]), &tool(0, &[]), SAME), None);
    }

    #[test]
    fn two_tools_join_their_enchantments() {
        let own = tool(0, &[("sharpness", 3), ("unbreaking", 1)]);
        let other = tool(0, &[("sharpness", 3), ("unbreaking", 3), ("mending", 1)]);
        let made = make(&own, &other, SAME).unwrap();
        let joined = levels(&[("sharpness", 4), ("unbreaking", 3), ("mending", 1)]);
        assert_eq!(made.enchantments, joined);
        // The price is for the whole new level.
        assert_eq!(made.levels, 4 + 2 * 3 + 4);
        assert_eq!(made.damage, Some(0));
    }

    #[test]
    fn a_level_stops_at_its_highest_but_is_paid_again() {
        let own = tool(0, &[("sharpness", 5)]);
        let made = make(&own, &own, SAME).unwrap();
        assert_eq!(made.enchantments, levels(&[("sharpness", 5)]));
        assert_eq!(made.levels, 5);
    }

    #[test]
    fn a_book_costs_half_and_at_least_one() {
        let made = make(
            &tool(700, &[]),
            &book(&[("sharpness", 5), ("mending", 1)]),
            BOOK,
        )
        .unwrap();
        assert_eq!(
            made.enchantments,
            levels(&[("sharpness", 5), ("mending", 1)])
        );
        assert_eq!((made.damage, made.levels), (Some(700), 5 + 2));
        assert_eq!(made.used, 0);
    }

    #[test]
    fn what_does_not_go_together_is_refused_and_paid_beside_what_does() {
        let own = tool(0, &[("smite", 2)]);
        assert_eq!(make(&own, &book(&[("sharpness", 5)]), BOOK), None);
        assert_eq!(make(&own, &book(&[("protection", 1)]), BOOK), None);
        let made = make(&own, &book(&[("sharpness", 5), ("unbreaking", 1)]), BOOK).unwrap();
        assert_eq!(
            made.enchantments,
            levels(&[("smite", 2), ("unbreaking", 1)])
        );
        assert_eq!(made.levels, 2);
    }

    #[test]
    fn a_book_joins_a_book() {
        let made = make(&book(&[("sharpness", 2)]), &book(&[("sharpness", 2)]), BOOK).unwrap();
        assert_eq!(made.enchantments, levels(&[("sharpness", 3)]));
        assert_eq!((made.damage, made.levels), (None, 3));
        let mut stack = book(&[("sharpness", 2)]);
        stack.count = 2;
        assert_eq!(make(&stack, &book(&[("sharpness", 2)]), BOOK), None);
    }

    #[test]
    fn nothing_and_other_things_make_nothing() {
        let own = tool(1000, &[]);
        assert_eq!(anvil_result(&own, None, &Sword), None);
        assert_eq!(make(&own, &diamonds(1), Bond::default()), None);
        assert_eq!(make(&own, &book(&[]), BOOK), None);
        assert_eq!(make(&own, &book(&[("unheard_of", 1)]), BOOK), None);
        // Two of a kind that do not wear.
        assert_eq!(make(&diamonds(1), &diamonds(1), SAME), None);
    }
}
