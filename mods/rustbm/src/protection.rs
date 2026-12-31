use crate::explosive::{Kind, What};
use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flags {
    pub global: bool,

    pub explosive: bool,

    pub minecart: bool,

    pub missile: bool,

    pub grenade: bool,

    #[serde(default)]
    pub railgun: bool,

    pub kinds: Vec<Kind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carrier {
    Grenade,
    Missile,
    Minecart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub dimension: i32,

    pub min: BlockPos,

    pub max: BlockPos,

    pub flags: Flags,
}

impl Region {
    #[must_use]
    pub fn new(dimension: i32, a: BlockPos, b: BlockPos, flags: Flags) -> Self {
        Self {
            dimension,
            min: BlockPos::new(a.0.min(b.0), a.1.min(b.1), a.2.min(b.2)),
            max: BlockPos::new(a.0.max(b.0), a.1.max(b.1), a.2.max(b.2)),
            flags,
        }
    }

    #[must_use]
    fn contains(&self, dimension: i32, pos: BlockPos) -> bool {
        let (lo, hi, p) = (self.min.to_array(), self.max.to_array(), pos.to_array());
        dimension == self.dimension && (0..3).all(|i| lo[i] <= p[i] && p[i] <= hi[i])
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protection {
    pub regions: Vec<Region>,

    #[serde(default)]
    pub disabled: Vec<Kind>,
}

impl Protection {
    #[must_use]
    pub fn disabled(&self, kind: Kind) -> bool {
        self.disabled.contains(&kind)
    }

    #[must_use]
    pub fn banned(&self, dimension: i32, pos: BlockPos, what: What) -> bool {
        self.any(dimension, pos, |f| {
            f.global || f.explosive || matches!(what, What::Kind(k) if f.kinds.contains(&k))
        })
    }

    #[must_use]
    pub fn banned_kind(&self, dimension: i32, pos: BlockPos, kind: Kind) -> bool {
        self.any(dimension, pos, |f| f.kinds.contains(&kind))
    }

    #[must_use]
    pub fn banned_spread(&self, dimension: i32, pos: BlockPos) -> bool {
        self.any(dimension, pos, |f| {
            f.global || f.explosive || f.minecart || f.missile || f.grenade
        })
    }

    #[must_use]
    pub fn banned_railgun(&self, dimension: i32, pos: BlockPos) -> bool {
        self.any(dimension, pos, |f| f.global || f.railgun)
    }

    #[must_use]
    pub fn banned_carrier(&self, dimension: i32, pos: BlockPos, carrier: Carrier) -> bool {
        self.any(dimension, pos, |f| {
            f.global
                || match carrier {
                    Carrier::Grenade => f.grenade,
                    Carrier::Missile => f.missile,
                    Carrier::Minecart => f.minecart,
                }
        })
    }

    #[must_use]
    fn any(&self, dimension: i32, pos: BlockPos, bans: impl Fn(&Flags) -> bool) -> bool {
        self.regions
            .iter()
            .any(|r| r.contains(dimension, pos) && bans(&r.flags))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(flags: Flags) -> Protection {
        let region = Region::new(0, BlockPos::new(10, 0, 10), BlockPos::new(0, 5, 0), flags);
        Protection {
            regions: vec![region],
            ..Protection::default()
        }
    }

    const INSIDE: BlockPos = BlockPos::new(5, 2, 5);
    const OUTSIDE: BlockPos = BlockPos::new(11, 2, 5);

    #[test]
    fn explosive_flag_bans_inside_the_region_only() {
        let p = boxed(Flags {
            explosive: true,
            ..Flags::default()
        });
        let nuclear = What::Kind(Kind::Nuclear);
        assert!(p.banned(0, INSIDE, nuclear));
        assert!(!p.banned(0, OUTSIDE, nuclear));
        assert!(!p.banned(1, INSIDE, nuclear));
    }

    #[test]
    fn kind_flag_bans_that_kind_only() {
        let p = boxed(Flags {
            kinds: vec![Kind::Nuclear],
            ..Flags::default()
        });
        assert!(p.banned(0, INSIDE, What::Kind(Kind::Nuclear)));
        assert!(!p.banned(0, INSIDE, What::Kind(Kind::Emp)));
    }

    #[test]
    fn grenade_flag_does_not_ban_explosives() {
        let p = boxed(Flags {
            grenade: true,
            ..Flags::default()
        });
        assert!(p.banned_carrier(0, INSIDE, Carrier::Grenade));
        assert!(!p.banned_carrier(0, INSIDE, Carrier::Missile));
        assert!(!p.banned(0, INSIDE, What::Kind(Kind::Nuclear)));
    }

    #[test]
    fn global_flag_bans_everything() {
        let p = boxed(Flags {
            global: true,
            ..Flags::default()
        });
        assert!(p.banned(0, INSIDE, What::Kind(Kind::Condensed)));
        assert!(p.banned_carrier(0, INSIDE, Carrier::Minecart));
        assert!(!p.banned(0, OUTSIDE, What::Kind(Kind::Condensed)));
    }
}
