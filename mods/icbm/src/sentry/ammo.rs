#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Ammo {
    BulletShell = 0,

    Bullet = 1,

    RailgunBullet = 2,

    AntimatterBullet = 3,
}

const KINDS: [Ammo; 4] = [
    Ammo::BulletShell,
    Ammo::Bullet,
    Ammo::RailgunBullet,
    Ammo::AntimatterBullet,
];

impl Ammo {
    pub const fn meta(self) -> i32 {
        self as i32
    }

    pub fn from_meta(meta: i32) -> Option<Self> {
        KINDS.get(usize::try_from(meta).ok()?).copied()
    }
}

pub const GUN_AMMO: Ammo = Ammo::Bullet;

pub const GUN_DAMAGE: f32 = 3.0;

pub fn railgun_ammo(antimatter: u32, railgun: u32) -> Option<Ammo> {
    if antimatter > 0 {
        Some(Ammo::AntimatterBullet)
    } else if railgun > 0 {
        Some(Ammo::RailgunBullet)
    } else {
        None
    }
}

pub fn spend_one(stock: u32) -> Option<u32> {
    stock.checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metas_match_the_item_and_round_trip() {
        assert_eq!(Ammo::Bullet.meta(), 1);
        assert_eq!(Ammo::from_meta(3), Some(Ammo::AntimatterBullet));
        assert_eq!(Ammo::from_meta(4), None);
        assert_eq!(Ammo::from_meta(-1), None);
    }

    #[test]
    fn railgun_takes_antimatter_first_then_its_own_bullet() {
        assert_eq!(railgun_ammo(1, 5), Some(Ammo::AntimatterBullet));
        assert_eq!(railgun_ammo(0, 5), Some(Ammo::RailgunBullet));
        assert_eq!(railgun_ammo(0, 0), None);
    }

    #[test]
    fn a_shot_takes_one_and_an_empty_stock_fires_nothing() {
        assert_eq!(spend_one(3), Some(2));
        assert_eq!(spend_one(1), Some(0));
        assert_eq!(spend_one(0), None);
    }
}
