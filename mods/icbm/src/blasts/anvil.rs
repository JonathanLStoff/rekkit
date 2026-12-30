use super::shrapnel::Spray;
use crate::blasts::{Blast, Flow, World};

#[derive(Debug)]
pub struct Anvil {
    spray: Spray,
}

impl Anvil {
    #[must_use]
    pub fn new(grenade: bool) -> Self {
        Self {
            spray: Spray::new(20, true, false, grenade),
        }
    }
}

impl Blast for Anvil {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        self.spray.throw(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blasts::{shrapnel::testing::fire, Act};

    #[test]
    fn fragments_are_anvil_and_not_burning() {
        let acts = fire(&mut Anvil::new(true), 4000);
        assert_eq!(acts.len(), 100);
        assert!(acts.iter().all(|a| matches!(
            a,
            Act::Fragment {
                anvil: true,
                burning: false,
                ..
            }
        )));
    }
}
