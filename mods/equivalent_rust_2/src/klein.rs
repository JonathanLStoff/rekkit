//! Klein stars: tiers, point capacities, the all-or-nothing point rules and the bar.

/// The six Klein star tiers, Ein (level 1) to Omega (level 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Star {
    Ein,
    Zwei,
    Drei,
    Vier,
    Sphere,
    Omega,
}

/// The bar's length: damage 1001 is empty.
const BAR: i32 = 1001;

impl Star {
    /// The star for a full item id, or None for any other item.
    pub fn from_id(id: &str) -> Option<Star> {
        Some(match id {
            "equivalent_rust_2:klein_star_ein" => Star::Ein,
            "equivalent_rust_2:klein_star_zwei" => Star::Zwei,
            "equivalent_rust_2:klein_star_drei" => Star::Drei,
            "equivalent_rust_2:klein_star_vier" => Star::Vier,
            "equivalent_rust_2:klein_star_sphere" => Star::Sphere,
            "equivalent_rust_2:klein_star_omega" => Star::Omega,
            _ => return None,
        })
    }

    /// Tier, 1 to 6.
    pub fn level(self) -> u8 {
        match self {
            Star::Ein => 1,
            Star::Zwei => 2,
            Star::Drei => 3,
            Star::Vier => 4,
            Star::Sphere => 5,
            Star::Omega => 6,
        }
    }

    /// Maximum points.
    pub fn capacity(self) -> i32 {
        match self {
            Star::Ein => 50_000,
            Star::Zwei => 200_000,
            Star::Drei => 800_000,
            Star::Vier => 3_200_000,
            Star::Sphere => 12_800_000,
            Star::Omega => 51_200_000,
        }
    }

    /// The new points, or None (nothing changes) when the star would overflow.
    pub fn add(self, points: i32, amount: i32) -> Option<i32> {
        (points <= self.capacity() - amount).then_some(points + amount)
    }

    /// The new points, or None (nothing changes) when the star holds too few.
    pub fn take(self, points: i32, amount: i32) -> Option<i32> {
        (points >= amount).then_some(points - amount)
    }

    /// Bar damage for the points: 0 when empty, 1 when over capacity, else 1001 - points / (capacity / 1000).
    pub fn damage(self, points: i32) -> u32 {
        if points == 0 {
            return 0;
        }
        let capacity = self.capacity();
        if points > capacity {
            return 1;
        }
        u32::try_from(BAR - points / (capacity / 1000)).unwrap_or(0)
    }
}
