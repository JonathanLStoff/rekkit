use serde::{Deserialize, Serialize};

use crate::blasts::Act;
use crate::explosive::{Kind, What};
use crate::fragment::Fate;

const MIN_FUSE: u32 = 60;

const CART_KINDS: u8 = 13;

const SMOKE_HEIGHT: f64 = 0.8;

const HALF_HEIGHT: f64 = 0.35;

#[must_use]
pub fn has_cart(kind: Kind) -> bool {
    kind.id() < CART_KINDS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cart {
    pub kind: Kind,

    pub fuse: u32,

    pub primed: bool,
}

impl Cart {
    #[must_use]
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            fuse: kind.fuse().max(MIN_FUSE),
            primed: false,
        }
    }

    #[must_use]
    pub fn drop_item(&self) -> Option<Kind> {
        (!self.primed).then_some(self.kind)
    }

    pub fn tick(&mut self, at: [f64; 3], on_powered_rail: bool, acts: &mut Vec<Act>) -> Fate {
        if !self.primed {
            self.primed = on_powered_rail;
            return Fate::Flying;
        }
        let at = [at[0], at[1] + HALF_HEIGHT, at[2]];
        if self.fuse == 0 {
            acts.push(Act::Particles {
                name: "hugeexplosion",
                at,
                motion: [0.0; 3],
            });
            acts.push(Act::Next {
                what: What::Kind(self.kind),
                at,
                grenade: false,
            });
            return Fate::Gone;
        }
        acts.push(Act::Particles {
            name: "largesmoke",
            at: [at[0], at[1] + SMOKE_HEIGHT, at[2]],
            motion: [0.0; 3],
        });
        self.fuse -= 1;
        Fate::Flying
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_on_a_powered_rail_and_explodes_after_its_fuse() {
        let mut cart = Cart::new(Kind::Condensed);
        let mut acts = Vec::new();
        assert_eq!(cart.tick([0.0; 3], true, &mut acts), Fate::Flying);
        assert!(cart.primed);

        let mut flying = 0;
        while cart.tick([0.0; 3], false, &mut acts) == Fate::Flying {
            flying += 1;
        }
        assert_eq!(flying, 60);
        assert!(matches!(
            acts.last(),
            Some(Act::Next {
                what: What::Kind(Kind::Condensed),
                ..
            })
        ));
    }
}
