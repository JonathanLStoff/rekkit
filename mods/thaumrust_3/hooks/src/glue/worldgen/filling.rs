use mod_api::*;

pub fn fill(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], data: Compound, what: &str) {
    ensure_entity(&mut Placed { host, level, at });
    let filled = host
        .block_entity(level, at)
        .map(|entity| entity.merge_data(host, data));
    if !matches!(filled, Some(Ok(true))) {
        log::warn!("{what} at {at:?} was not filled: {filled:?}");
    }
}

trait Spot {
    type State: Copy;

    fn has_entity(&self) -> bool;
    fn state(&self) -> Option<Self::State>;
    fn air(&self) -> Option<Self::State>;
    fn set(&mut self, state: Self::State);
}

fn ensure_entity(spot: &mut impl Spot) {
    if spot.has_entity() {
        return;
    }
    if let (Some(state), Some(air)) = (spot.state(), spot.air()) {
        spot.set(air);
        spot.set(state);
    }
}

struct Placed<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
}

impl Spot for Placed<'_> {
    type State = BlockState;

    fn has_entity(&self) -> bool {
        self.host.block_entity(self.level, self.at).is_some()
    }

    fn state(&self) -> Option<BlockState> {
        self.level.block_state(self.host, self.at)
    }

    fn air(&self) -> Option<BlockState> {
        self.host.block_state_id("minecraft:air")
    }

    fn set(&mut self, state: BlockState) {
        let flags = BlockUpdateFlags::CLIENTS
            | BlockUpdateFlags::KNOWN_SHAPE
            | BlockUpdateFlags::SUPPRESS_DROPS;
        if let Err(error) = self.level.set_block(self.host, self.at, state, flags) {
            log::error!("the block at {:?} was not put again: {error:?}", self.at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AIR: &str = "minecraft:air";
    const CHEST: &str = "minecraft:chest[facing=west]";

    struct Fake {
        block: &'static str,
        entity: bool,
        writes: usize,
    }

    impl Spot for Fake {
        type State = &'static str;

        fn has_entity(&self) -> bool {
            self.entity
        }

        fn state(&self) -> Option<&'static str> {
            Some(self.block)
        }

        fn air(&self) -> Option<&'static str> {
            Some(AIR)
        }

        fn set(&mut self, state: &'static str) {
            self.writes += 1;
            if self.block != state {
                self.block = state;
                self.entity = state != AIR;
            }
        }
    }

    fn chest(entity: bool) -> Fake {
        Fake {
            block: CHEST,
            entity,
            writes: 0,
        }
    }

    #[test]
    fn a_block_without_its_block_entity_gets_one_and_keeps_its_state() {
        let mut spot = chest(false);
        ensure_entity(&mut spot);
        assert!(spot.entity);
        assert_eq!(spot.block, CHEST);
    }

    #[test]
    fn a_block_with_its_block_entity_is_not_touched() {
        let mut spot = chest(true);
        ensure_entity(&mut spot);
        assert!(spot.entity);
        assert_eq!(spot.writes, 0);
    }
}
