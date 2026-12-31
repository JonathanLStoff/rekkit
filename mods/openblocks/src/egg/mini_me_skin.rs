//! Whose face a mini me has (`EntityMiniMe.getLocationSkin`).

/// The game's own skins: a player without one has the one of his UUID.
const NAMES: [&str; 9] = [
    "alex", "ari", "efe", "kai", "makena", "noor", "steve", "sunny", "zuri",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skin {
    pub texture: String,
    pub slim: bool,
}

/// What the game gives a player without a skin (`DefaultPlayerSkin`); nobody is Steve.
pub fn default_skin(owner: Option<u128>) -> Skin {
    let place = owner.map_or(15, |id| {
        // `UUID.hashCode`.
        let halves = (id >> 64) as u64 ^ id as u64;
        let hash = (halves >> 32) as u32 ^ halves as u32;
        (hash as i32).rem_euclid(2 * NAMES.len() as i32) as usize
    });
    let slim = place < NAMES.len();
    let arms = if slim { "slim" } else { "wide" };
    Skin {
        texture: format!("entity/player/{arms}/{}", NAMES[place % NAMES.len()]),
        slim,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_steve() {
        let steve = default_skin(None);
        assert_eq!(steve.texture, "entity/player/wide/steve");
        assert!(!steve.slim);
    }

    #[test]
    fn a_uuid_has_its_own() {
        let of = |id| default_skin(Some(id));
        assert_eq!(of(0).texture, "entity/player/slim/alex");
        assert_eq!(of(17).texture, "entity/player/wide/zuri");
        assert_eq!(of(18), of(0));
        // The four parts of a UUID all count.
        assert_eq!(of(1 << 96), of(1));
        // -1 modulo 18, as Java's `floorMod`.
        assert_eq!(of(0xFFFF_FFFF), of(17));
    }
}
