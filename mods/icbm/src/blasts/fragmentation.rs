use super::shrapnel::Spray;
use crate::blasts::{Blast, Flow, World};

#[derive(Debug)]
pub struct Fragmentation {
    spray: Spray,
}

impl Fragmentation {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            spray: Spray::new(15, false, true, grenade),
        }
    }
}

impl Blast for Fragmentation {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        self.spray.throw(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{shrapnel::testing::fire, Act};

    #[test]
    fn grenade_grid_is_49_and_burning() {
        let acts = fire(&mut Fragmentation::new(true), 4000);
        assert_eq!(acts.len(), 49);
        assert!(acts
            .iter()
            .all(|a| matches!(a, Act::Fragment { burning: true, .. })));
    }
}
