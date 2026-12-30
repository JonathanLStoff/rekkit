//! What a dead player's drops do (`PlayerDeathHandler.onPlayerDrops`): into a grave, or as without
//! the mod.

/// What is known when a player's things are about to drop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Death {
    /// A machine's stand-in.
    pub is_fake: bool,
    /// Another mod stopped the drops.
    pub cancelled: bool,
    pub keep_inventory: bool,
    /// The rule `openblocks:spawn_graves`.
    pub spawn_graves: bool,
    /// The setting `graves.requiresGraveInInv`.
    pub needs_grave: bool,
    pub is_creative: bool,
}

/// Why there is no grave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    FakePlayer,
    Cancelled,
    Drops,
    Rule,
    GraveCarried,
}

/// What a grave will get.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load<S> {
    pub loot: Vec<S>,
    /// The grave item that this grave uses up.
    pub used: Option<S>,
}

impl<S> Load<S> {
    /// Everything of a grave that could not be placed.
    pub fn all(self) -> impl Iterator<Item = S> {
        self.loot.into_iter().chain(self.used)
    }
}

/// Takes the drops for a grave. Where there is none, they stay as they are and drop as without the
/// mod; the original deleted them when the grave item was missing.
///
/// `take_grave` takes one grave item off a stack: None if the stack is something else, else the
/// item and what is left of the stack.
pub fn plan<S>(
    death: Death,
    drops: &mut Vec<S>,
    take_grave: impl Fn(&S) -> Option<(S, Option<S>)>,
) -> Result<Load<S>, No> {
    if death.is_fake {
        return Err(No::FakePlayer);
    }
    if death.cancelled {
        return Err(No::Cancelled);
    }
    if drops.is_empty() {
        return Err(No::Drops);
    }
    if death.keep_inventory || !death.spawn_graves {
        return Err(No::Rule);
    }
    let mut used = None;
    if death.needs_grave && !death.is_creative {
        let mut stacks = drops.iter().enumerate();
        let found = stacks.find_map(|(index, stack)| Some((index, take_grave(stack)?)));
        let (index, (grave, left)) = found.ok_or(No::GraveCarried)?;
        drops.splice(index..=index, left);
        used = Some(grave);
    }
    let loot = std::mem::take(drops);
    Ok(Load { loot, used })
}

#[cfg(test)]
mod tests {
    use super::*;

    type Stack = (&'static str, u32);

    const DEATH: Death = Death {
        is_fake: false,
        cancelled: false,
        keep_inventory: false,
        spawn_graves: true,
        needs_grave: false,
        is_creative: false,
    };
    const NEEDS: Death = Death {
        needs_grave: true,
        ..DEATH
    };

    fn take(stack: &Stack) -> Option<(Stack, Option<Stack>)> {
        let &(item, count) = stack;
        (item == "grave").then(|| ((item, 1), (count > 1).then_some((item, count - 1))))
    }

    fn carried() -> Vec<Stack> {
        vec![("dirt", 64), ("grave", 2), ("dirt", 3), ("sword", 1)]
    }

    #[test]
    fn a_grave_takes_every_stack_once() {
        let mut drops = carried();
        let load = plan(DEATH, &mut drops, take).unwrap();
        assert!(drops.is_empty());
        assert_eq!((load.loot, load.used), (carried(), None));
    }

    #[test]
    fn without_a_grave_every_stack_drops_as_it_would() {
        let stopped = |stop: fn(&mut Death), why| {
            let mut death = DEATH;
            stop(&mut death);
            let mut drops = carried();
            assert_eq!(plan(death, &mut drops, take), Err(why));
            assert_eq!(drops, carried(), "{why:?}");
        };
        stopped(|death| death.is_fake = true, No::FakePlayer);
        stopped(|death| death.cancelled = true, No::Cancelled);
        stopped(|death| death.keep_inventory = true, No::Rule);
        stopped(|death| death.spawn_graves = false, No::Rule);
    }

    #[test]
    fn no_drops_no_grave() {
        assert_eq!(plan(DEATH, &mut Vec::new(), take), Err(No::Drops));
    }

    #[test]
    fn the_grave_item_is_the_price_where_the_setting_says_so() {
        let mut drops = carried();
        let load = plan(NEEDS, &mut drops, take).unwrap();
        assert!(drops.is_empty());
        assert_eq!(load.used, Some(("grave", 1)));
        assert_eq!(load.loot[1], ("grave", 1));
        // A grave that finds no place gives it back.
        let count: u32 = load.all().map(|(_, count)| count).sum();
        assert_eq!(count, 70);
    }

    #[test]
    fn the_last_grave_item_leaves_no_empty_stack() {
        let mut drops = vec![("grave", 1), ("dirt", 5)];
        let load = plan(NEEDS, &mut drops, take).unwrap();
        assert_eq!(load.loot, [("dirt", 5)]);
    }

    #[test]
    fn who_carries_no_grave_item_loses_nothing() {
        let mut drops = vec![("dirt", 5)];
        assert_eq!(plan(NEEDS, &mut drops, take), Err(No::GraveCarried));
        assert_eq!(drops, [("dirt", 5)]);
    }

    #[test]
    fn in_creative_no_grave_item_is_needed() {
        let mut drops = vec![("dirt", 5), ("grave", 1)];
        let death = Death {
            is_creative: true,
            ..NEEDS
        };
        let load = plan(death, &mut drops, take).unwrap();
        assert_eq!((load.loot.len(), load.used), (2, None));
    }
}
