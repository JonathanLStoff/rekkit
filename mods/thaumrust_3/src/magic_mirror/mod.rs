//! Magic mirror (`TileMirror`, `BlockMirrorItem`): the link between two mirrors, on the block and on the item.
//!
//! The rules see the world through [`Mirrors`], so that they hold across dimensions and can be tested without
//! a game. `transport` is what goes through a linked pair.

pub mod transport;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const BLOCK: &str = "thaumrust_3:magic_mirror";
/// The state property that shows a mirror as linked. The truth is in [`Mirror`].
pub const LINKED: &str = "linked";
/// On making a linked mirror: sound, volume, pitch.
pub const LINK_SOUND: (&str, f32, f32) = ("thaumrust_3:jar", 1.0, 2.0);
pub const ALREADY_LINKED: &str = "That mirror is already linked to a valid destination.";

/// Where a mirror hangs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub dimension: String,
    pub pos: [i32; 3],
}

const POS_KEYS: [&str; 3] = ["linkX", "linkY", "linkZ"];
const DIMENSION_KEY: &str = "linkDim";

impl Place {
    pub fn new(dimension: &str, pos: [i32; 3]) -> Self {
        Self {
            dimension: dimension.to_owned(),
            pos,
        }
    }

    pub fn chunk(&self) -> [i32; 2] {
        [self.pos[0] >> 4, self.pos[2] >> 4]
    }

    /// The entries of a linked item's custom data.
    pub fn to_item(&self) -> HashMap<String, String> {
        let pos = POS_KEYS.iter().zip(self.pos);
        let mut data: HashMap<_, _> = pos
            .map(|(key, at)| ((*key).to_owned(), at.to_string()))
            .collect();
        data.insert(DIMENSION_KEY.to_owned(), self.dimension.clone());
        data
    }

    /// The link an item carries, if any.
    pub fn from_item(data: &HashMap<String, String>) -> Option<Self> {
        let mut pos = [0; 3];
        for (at, key) in pos.iter_mut().zip(POS_KEYS) {
            *at = data.get(key)?.parse().ok()?;
        }
        Some(Self::new(data.get(DIMENSION_KEY)?, pos))
    }

    /// The line in the tooltip of an item with this link.
    pub fn tooltip(&self) -> String {
        let [x, y, z] = self.pos;
        format!(
            "Linked to {x},{y},{z} in {}",
            dimension_name(&self.dimension)
        )
    }
}

/// The name of a dimension as the original shows it; for one of another mod, made from its id.
pub fn dimension_name(id: &str) -> String {
    match id {
        "minecraft:overworld" => "Overworld".into(),
        "minecraft:the_nether" => "Nether".into(),
        "minecraft:the_end" => "The End".into(),
        _ => {
            let path = id.split_once(':').map_or(id, |(_, path)| path);
            let words = path.split(['_', '/']).filter(|word| !word.is_empty());
            let words = words.map(|word| {
                let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
                first.to_uppercase() + rest
            });
            words.collect::<Vec<_>>().join(" ")
        }
    }
}

/// What a placed mirror saves.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mirror {
    /// The other mirror, as long as this one takes itself for linked.
    pub link: Option<Place>,
    /// Items passed since the last vis was paid.
    pub item_count: i32,
}

/// What is at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// Its dimension or chunk cannot be had now, so nothing is known.
    Unreachable,
    /// No mirror.
    Nothing,
    Mirror(Mirror),
}

/// The mirrors of all dimensions.
pub trait Mirrors {
    /// Loads the chunk if need be.
    fn get(&mut self, at: &Place) -> Found;
    fn is_loaded(&self, at: &Place) -> bool;
    /// Saves a mirror that `get` found, and shows it to the players.
    fn set(&mut self, at: &Place, mirror: &Mirror);
}

/// The partner of the mirror at `here` if it is there and points back (`isLinkValid`). A broken link is
/// forgotten; one into a dimension that cannot be had now stays, but is not valid.
pub fn valid_link(world: &mut impl Mirrors, here: &Place) -> Option<Place> {
    let Found::Mirror(mut mirror) = world.get(here) else {
        return None;
    };
    let link = mirror.link.clone()?;
    match world.get(&link) {
        Found::Unreachable => None,
        Found::Mirror(other) if other.link.as_ref() == Some(here) => Some(link),
        Found::Nothing | Found::Mirror(_) => {
            mirror.link = None;
            world.set(here, &mirror);
            None
        }
    }
}

/// Links the mirror just placed at `here` with the one its item names, both ways (`restoreLink`), unless that
/// one is gone or has a valid link by now. True if they are linked.
pub fn restore(world: &mut impl Mirrors, here: &Place, link: &Place) -> bool {
    if !matches!(world.get(link), Found::Mirror(_)) || valid_link(world, link).is_some() {
        return false;
    }
    for (at, to) in [(link, here), (here, link)] {
        // Read again: the check may have changed it, and both may be the same one.
        let Found::Mirror(mut mirror) = world.get(at) else {
            return false;
        };
        mirror.link = Some(to.clone());
        world.set(at, &mirror);
    }
    true
}

/// Unlinks the partner of a broken mirror (`invalidateLink`). One in a chunk that is not loaded finds out by
/// itself when it is next used.
pub fn unlink(world: &mut impl Mirrors, link: &Place) {
    if !world.is_loaded(link) {
        return;
    }
    if let Found::Mirror(mut other) = world.get(link) {
        other.link = None;
        world.set(link, &other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    #[derive(Default)]
    struct World {
        mirrors: Vec<(Place, Mirror)>,
        closed: Vec<String>,
        unloaded: Vec<Place>,
    }

    impl World {
        fn with(places: &[&Place]) -> Self {
            let mirrors = places.iter().map(|at| ((*at).clone(), Mirror::default()));
            Self {
                mirrors: mirrors.collect(),
                ..Self::default()
            }
        }

        fn link(&mut self, at: &Place) -> Option<Place> {
            match self.get(at) {
                Found::Mirror(mirror) => mirror.link,
                found => panic!("{found:?}"),
            }
        }

        fn remove(&mut self, at: &Place) {
            self.mirrors.retain(|(place, _)| place != at);
        }
    }

    impl Mirrors for World {
        fn get(&mut self, at: &Place) -> Found {
            if self.closed.contains(&at.dimension) {
                return Found::Unreachable;
            }
            let found = self.mirrors.iter().find(|(place, _)| place == at);
            found.map_or(Found::Nothing, |(_, mirror)| Found::Mirror(mirror.clone()))
        }

        fn is_loaded(&self, at: &Place) -> bool {
            !self.closed.contains(&at.dimension) && !self.unloaded.contains(at)
        }

        fn set(&mut self, at: &Place, mirror: &Mirror) {
            let slot = self.mirrors.iter_mut().find(|(place, _)| place == at);
            slot.expect("only a mirror that was found is saved").1 = mirror.clone();
        }
    }

    fn places() -> [Place; 3] {
        [
            Place::new(OVERWORLD, [1, 64, -3]),
            // The same numbers in another dimension are another place.
            Place::new(NETHER, [1, 64, -3]),
            Place::new(OVERWORLD, [-17, 70, 33]),
        ]
    }

    #[test]
    fn placing_a_linked_mirror_links_both_ways_across_dimensions() {
        let [a, b, _] = places();
        let mut world = World::with(&[&a, &b]);
        assert!(restore(&mut world, &b, &a));
        assert_eq!(world.link(&a), Some(b.clone()));
        assert_eq!(world.link(&b), Some(a.clone()));
        assert_eq!(valid_link(&mut world, &a), Some(b.clone()));
        assert_eq!(valid_link(&mut world, &b), Some(a));
    }

    #[test]
    fn a_mirror_linked_meanwhile_is_not_taken_over() {
        let [a, b, c] = places();
        let mut world = World::with(&[&a, &b, &c]);
        assert!(restore(&mut world, &b, &a));
        assert!(!restore(&mut world, &c, &a));
        assert_eq!(world.link(&a), Some(b));
        assert_eq!(world.link(&c), None);
    }

    #[test]
    fn a_destination_with_a_broken_link_can_be_linked_again() {
        let [a, b, c] = places();
        let mut world = World::with(&[&a, &b, &c]);
        assert!(restore(&mut world, &b, &a));
        world.remove(&b);
        assert!(restore(&mut world, &c, &a));
        assert_eq!(world.link(&a), Some(c));
    }

    #[test]
    fn a_destination_that_is_gone_links_nothing() {
        let [a, b, _] = places();
        let mut world = World::with(&[&b]);
        assert!(!restore(&mut world, &b, &a));
        assert_eq!(world.link(&b), None);
    }

    #[test]
    fn a_link_that_does_not_point_back_is_forgotten_and_the_count_kept() {
        let [a, b, c] = places();
        for other in [None, Some(c)] {
            let mut world = World::with(&[&a, &b]);
            let mirror = |link, item_count| Mirror { link, item_count };
            world.set(&a, &mirror(Some(b.clone()), 9));
            world.set(&b, &mirror(other, 0));
            assert_eq!(valid_link(&mut world, &a), None);
            assert_eq!(world.get(&a), Found::Mirror(mirror(None, 9)));
        }
    }

    #[test]
    fn a_closed_dimension_keeps_the_link() {
        let [a, b, _] = places();
        let mut world = World::with(&[&a, &b]);
        assert!(restore(&mut world, &b, &a));
        world.closed.push(NETHER.into());
        assert_eq!(valid_link(&mut world, &a), None);
        assert_eq!(world.link(&a), Some(b.clone()));
        world.closed.clear();
        assert_eq!(valid_link(&mut world, &a), Some(b));
    }

    #[test]
    fn breaking_one_unlinks_the_other_and_its_item_links_them_again() {
        let [a, b, c] = places();
        let mut world = World::with(&[&a, &b, &c]);
        assert!(restore(&mut world, &b, &a));
        let link = world.link(&b).unwrap();
        world.remove(&b);
        unlink(&mut world, &link);
        assert_eq!(world.link(&a), None);
        assert!(restore(&mut world, &c, &link));
        assert_eq!(world.link(&a), Some(c));
    }

    #[test]
    fn breaking_one_leaves_an_unloaded_partner_until_it_is_used() {
        let [a, b, _] = places();
        let mut world = World::with(&[&a, &b]);
        assert!(restore(&mut world, &b, &a));
        world.unloaded.push(a.clone());
        world.remove(&b);
        unlink(&mut world, &a);
        assert_eq!(world.link(&a), Some(b));
        assert_eq!(valid_link(&mut world, &a), None);
        assert_eq!(world.link(&a), None);
    }

    #[test]
    fn the_item_keeps_the_link_and_shows_it() {
        let [a, b, c] = places();
        for place in [&a, &b, &c] {
            assert_eq!(Place::from_item(&place.to_item()).as_ref(), Some(place));
        }
        assert_eq!(a.tooltip(), "Linked to 1,64,-3 in Overworld");
        assert_eq!(b.tooltip(), "Linked to 1,64,-3 in Nether");
        let end = Place::new("minecraft:the_end", [0, 1, 2]);
        assert_eq!(end.tooltip(), "Linked to 0,1,2 in The End");
        assert_eq!(dimension_name("some_mod:deep_dark"), "Deep Dark");
    }

    #[test]
    fn an_item_without_a_whole_link_has_none() {
        assert_eq!(Place::from_item(&HashMap::new()), None);
        for key in ["linkX", "linkY", "linkZ", "linkDim"] {
            let mut data = places()[0].to_item();
            data.remove(key);
            assert_eq!(Place::from_item(&data), None, "{key}");
        }
    }

    #[test]
    fn chunks_of_negative_places() {
        assert_eq!(places()[2].chunk(), [-2, 2]);
        assert_eq!(places()[0].chunk(), [0, -1]);
    }

    #[test]
    fn a_mirror_is_saved_whole() {
        let mirror = Mirror {
            link: Some(places()[1].clone()),
            item_count: 15,
        };
        let saved = serde_json::to_string(&mirror).unwrap();
        assert_eq!(serde_json::from_str::<Mirror>(&saved).unwrap(), mirror);
    }
}
