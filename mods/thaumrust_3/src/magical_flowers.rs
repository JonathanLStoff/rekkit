//! Shimmerleaf and cinderpearl: the soil and the light they need, and their wisps, smoke and flames. What they drop
//! is in their loot tables, their own light in their block files; nothing is saved.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flower {
    Shimmerleaf,
    Cinderpearl,
}

/// The soils of both, then the one only the cinderpearl takes.
pub const SOILS: [&str; 4] = [
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:farmland",
    "minecraft:sand",
];

/// The light a flower needs where it does not see the sky. Its own, 7, is not enough.
pub const LIGHT_NEEDED: i32 = 8;

/// The size of the shimmerleaf's wisps.
pub const WISP_SIZE: f32 = 0.2;

impl Flower {
    pub const ALL: [Self; 2] = [Self::Shimmerleaf, Self::Cinderpearl];

    pub fn id(self) -> &'static str {
        match self {
            Self::Shimmerleaf => "thaumrust_3:shimmerleaf",
            Self::Cinderpearl => "thaumrust_3:cinderpearl",
        }
    }

    /// The blocks it stands on.
    pub fn soils(self) -> &'static [&'static str] {
        match self {
            Self::Shimmerleaf => &SOILS[..3],
            Self::Cinderpearl => &SOILS,
        }
    }

    /// One display tick in this many shows its particles.
    pub fn display_odds(self) -> i32 {
        match self {
            Self::Shimmerleaf => 3,
            Self::Cinderpearl => 2,
        }
    }

    /// Where its particles appear, by two draws of 0 to 1 for each axis.
    pub fn particle_at(self, pos: [i32; 3], draws: [f32; 6]) -> [f64; 3] {
        let (middle, spread) = match self {
            Self::Shimmerleaf => ([0.5, 0.5, 0.5], [0.1, 0.15, 0.1]),
            Self::Cinderpearl => ([0.5, 0.6, 0.5], [0.1, 0.1, 0.1]),
        };
        std::array::from_fn(|axis| {
            let off = f64::from(draws[2 * axis]) - f64::from(draws[2 * axis + 1]);
            f64::from(pos[axis]) + middle[axis] + off * spread[axis]
        })
    }
}

/// Whether a flower that stands already can stay. Planting one asks only for the soil.
pub fn stays(on_soil: bool, light: i32, sees_sky: bool) -> bool {
    on_soil && (light >= LIGHT_NEEDED || sees_sky)
}

/// The pale blue-green of a wisp, by three draws of 0 to 1.
pub fn wisp_color(draws: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = draws.map(|draw| draw * 0.3);
    [0.3 + r, 0.7 + g, 0.7 + b]
}

/// The ticks a wisp lives, by a draw of 0 to 1.
pub fn wisp_life(draw: f32) -> i32 {
    (36.0 / (f64::from(draw) * 0.3 + 0.7)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_cinderpearl_stands_on_sand() {
        for flower in Flower::ALL {
            for soil in [
                "minecraft:grass_block",
                "minecraft:dirt",
                "minecraft:farmland",
            ] {
                assert!(flower.soils().contains(&soil));
            }
            for other in ["minecraft:stone", "minecraft:gravel", "minecraft:soul_sand"] {
                assert!(!flower.soils().contains(&other));
            }
        }
        assert!(!Flower::Shimmerleaf.soils().contains(&"minecraft:sand"));
        assert!(Flower::Cinderpearl.soils().contains(&"minecraft:sand"));
    }

    #[test]
    fn stays_with_light_8_or_the_sky_and_its_soil() {
        assert!(stays(true, 8, false));
        assert!(!stays(true, 7, false));
        assert!(stays(true, 0, true));
        assert!(!stays(false, 15, true));
    }

    #[test]
    fn particles_appear_near_the_middle() {
        let still = [0.4; 6];
        assert_eq!(
            Flower::Shimmerleaf.particle_at([1, 64, -3], still),
            [1.5, 64.5, -2.5]
        );
        assert_eq!(
            Flower::Cinderpearl.particle_at([0, 0, 0], still),
            [0.5, 0.6, 0.5]
        );
        let far = Flower::Shimmerleaf.particle_at([0; 3], [1.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
        assert_eq!(far, [0.6, 0.65, 0.4]);
        assert_eq!(Flower::Shimmerleaf.display_odds(), 3);
        assert_eq!(Flower::Cinderpearl.display_odds(), 2);
    }

    #[test]
    fn wisps_are_pale_blue_green_and_live_36_to_51_ticks() {
        assert_eq!(wisp_color([0.0; 3]), [0.3, 0.7, 0.7]);
        assert_eq!(wisp_color([1.0; 3]), [0.6, 1.0, 1.0]);
        assert_eq!((wisp_life(0.0), wisp_life(1.0)), (51, 36));
    }
}
