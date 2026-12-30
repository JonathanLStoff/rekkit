//! The warded jar (`TileJarFillable`, `BlockJar` meta 0): one aspect, up to 64, its item once broken, and how a
//! hit makes it wobble on a client.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

pub const BLOCK: &str = "thaumrust_3:warded_jar";
/// The item a jar with something in it becomes.
pub const FILLED: &str = "thaumrust_3:jar_of_essentia";
/// The most a jar holds.
pub const CAPACITY: i32 = 64;

/// The entries of the filled item's `minecraft:custom_data`: the aspect's key, and an int.
pub const ASPECT: &str = "aspect";
pub const AMOUNT: &str = "amount";

/// One aspect and its amount. An empty one takes any aspect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jar {
    aspect: Aspect,
    amount: i32,
}

impl Default for Jar {
    fn default() -> Self {
        Self::holding(Aspect::Unknown, 0)
    }
}

impl Jar {
    /// One with this in it, as far as it fits.
    pub fn holding(aspect: Aspect, amount: i32) -> Self {
        Self {
            aspect,
            amount: amount.clamp(0, CAPACITY),
        }
    }

    /// What a jar of essentia with this custom data holds; none for one without.
    pub fn from_item(data: &HashMap<String, String>) -> Option<Self> {
        let aspect = Aspect::from_key(data.get(ASPECT)?)?;
        let jar = Self::holding(aspect, data.get(AMOUNT)?.parse().ok()?);
        (jar.amount > 0).then_some(jar)
    }

    /// Adds what fits and returns the rest: all of it when another aspect is inside.
    #[must_use = "the rest is still the caller's"]
    pub fn add(&mut self, aspect: Aspect, amount: i32) -> i32 {
        if amount <= 0 || (self.amount > 0 && aspect != self.aspect) {
            return amount;
        }
        let added = amount.min(CAPACITY - self.amount);
        self.aspect = aspect;
        self.amount += added;
        amount - added
    }

    /// Takes the whole amount, or nothing and answers false.
    #[must_use = "nothing was taken if this is false"]
    pub fn take(&mut self, aspect: Aspect, amount: i32) -> bool {
        let taken = amount >= 0 && self.has(aspect, amount);
        if taken {
            self.amount -= amount;
        }
        taken
    }

    pub fn has(&self, aspect: Aspect, amount: i32) -> bool {
        aspect == self.aspect && self.amount >= amount
    }

    /// How much of this aspect is inside.
    pub fn amount(&self, aspect: Aspect) -> i32 {
        if aspect == self.aspect {
            self.amount
        } else {
            0
        }
    }

    /// What is inside; none when empty.
    pub fn contents(&self) -> Option<(Aspect, i32)> {
        (self.amount > 0).then_some((self.aspect, self.amount))
    }

    /// The same as a list, empty when the jar is.
    pub fn aspects(&self) -> AspectList {
        self.contents().into_iter().collect()
    }
}

// What a client shows.

/// Degrees after a hit; one less with each tick.
const TILT: i32 = 5;

/// A place and its tilt: `wobblex`, `wobblez`.
type Wobble = ([i32; 3], [i32; 2]);

/// The jars that wobble on a client.
pub struct Wobbles(Mutex<Vec<Wobble>>);

impl Default for Wobbles {
    fn default() -> Self {
        Self::new()
    }
}

impl Wobbles {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn jars(&self) -> MutexGuard<'_, Vec<Wobble>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A hit on the side that points along `face`; on the top or bottom a drawn side counts. `below` draws
    /// from 0 to its bound - 1. A jar that still wobbles goes on as it does.
    pub fn hit(&self, pos: [i32; 3], face: [i32; 3], below: impl FnOnce(i32) -> i32) {
        let mut jars = self.jars();
        if jars.iter().any(|(of, _)| *of == pos) {
            return;
        }
        let side = match face {
            [_, _, -1] => 0,
            [_, _, 1] => 1,
            [-1, _, _] => 2,
            [1, _, _] => 3,
            _ => below(4),
        };
        let tilt = match side {
            0 => [0, TILT],
            1 => [0, -TILT],
            2 => [TILT, 0],
            _ => [-TILT, 0],
        };
        jars.push((pos, tilt));
    }

    /// The tick of the jar at `pos`.
    pub fn tick(&self, pos: [i32; 3]) {
        self.jars().retain_mut(|(of, tilt)| {
            if *of != pos {
                return true;
            }
            *tilt = tilt.map(|by| by - by.signum());
            *tilt != [0; 2]
        });
    }

    /// The tilt of the jar at `pos` in degrees, for the renderer: `wobblex` (the original turns it around z),
    /// `wobblez` (around x).
    pub fn get(&self, pos: [i32; 3]) -> [f32; 2] {
        let jars = self.jars();
        let jar = jars.iter().find(|(of, _)| *of == pos);
        jar.map_or([0.0; 2], |(_, tilt)| tilt.map(|by| by as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fills_to_64_and_returns_the_rest() {
        let mut jar = Jar::default();
        for filled in 1..=8 {
            assert_eq!(jar.add(Aspect::Fire, 8), 0);
            assert_eq!(jar.amount(Aspect::Fire), filled * 8);
        }
        assert_eq!(jar.add(Aspect::Fire, 8), 8);
        let mut jar = Jar::holding(Aspect::Fire, 57);
        assert_eq!(jar.add(Aspect::Fire, 8), 1);
        assert_eq!(jar.amount(Aspect::Fire), 64);
    }

    #[test]
    fn it_refuses_another_aspect_until_it_is_empty() {
        let mut jar = Jar::holding(Aspect::Fire, 8);
        assert_eq!(jar.add(Aspect::Rock, 8), 8);
        assert_eq!(jar.contents(), Some((Aspect::Fire, 8)));
        assert!(jar.take(Aspect::Fire, 8));
        assert_eq!(jar.contents(), None);
        assert!(jar.aspects().is_empty());
        assert_eq!(jar.add(Aspect::Rock, 8), 0);
        assert_eq!(jar.amount(Aspect::Fire), 0);
        assert_eq!(jar.aspects().amount(Aspect::Rock), 8);
    }

    #[test]
    fn taking_is_all_or_nothing() {
        let mut jar = Jar::holding(Aspect::Fire, 15);
        assert!(jar.take(Aspect::Fire, 8));
        assert!(!jar.take(Aspect::Fire, 8));
        assert!(!jar.take(Aspect::Water, 1));
        assert!(!jar.take(Aspect::Fire, -1));
        assert!(jar.has(Aspect::Fire, 7) && !jar.has(Aspect::Fire, 8));
        assert_eq!(jar.contents(), Some((Aspect::Fire, 7)));
    }

    #[test]
    fn a_reload_keeps_aspect_and_amount() {
        for jar in [Jar::holding(Aspect::Wind, 99), Jar::default()] {
            let saved = serde_json::to_string(&jar).unwrap();
            assert_eq!(serde_json::from_str::<Jar>(&saved).unwrap(), jar);
        }
        assert_eq!(Jar::holding(Aspect::Wind, 99).amount(Aspect::Wind), 64);
        assert_eq!(Jar::holding(Aspect::Wind, -1).contents(), None);
    }

    #[test]
    fn an_item_without_whole_data_holds_nothing() {
        let item = |entries: &[(&str, &str)]| {
            let own = |(key, value): &(&str, &str)| ((*key).to_owned(), (*value).to_owned());
            Jar::from_item(&entries.iter().map(own).collect())
        };
        let full = item(&[(ASPECT, "fire"), (AMOUNT, "40")]);
        assert_eq!(full, Some(Jar::holding(Aspect::Fire, 40)));
        assert_eq!(item(&[]), None);
        assert_eq!(item(&[(ASPECT, "fire")]), None);
        assert_eq!(item(&[(ASPECT, "fire"), (AMOUNT, "0")]), None);
        assert_eq!(item(&[(ASPECT, "Ignis"), (AMOUNT, "4")]), None);
    }

    #[test]
    fn a_hit_tilts_the_jar_for_five_ticks() {
        let sides = [
            ([0, 0, -1], [0.0, 5.0]),
            ([0, 0, 1], [0.0, -5.0]),
            ([-1, 0, 0], [5.0, 0.0]),
            ([1, 0, 0], [-5.0, 0.0]),
            ([0, 1, 0], [5.0, 0.0]),
        ];
        let pos = [1, 2, 3];
        for (face, tilt) in sides {
            let wobbles = Wobbles::new();
            wobbles.hit(pos, face, |bound| bound - 2);
            assert_eq!(wobbles.get(pos), tilt);
            assert_eq!(wobbles.get([1, 2, 4]), [0.0; 2]);
            for _ in 0..4 {
                wobbles.tick(pos);
                wobbles.tick([1, 2, 4]);
                assert_ne!(wobbles.get(pos), [0.0; 2]);
            }
            wobbles.tick(pos);
            assert!(wobbles.jars().is_empty());
        }
    }

    #[test]
    fn only_a_jar_that_stands_still_takes_a_hit() {
        let wobbles = Wobbles::new();
        let (north, west) = ([0, 0, -1], [-1, 0, 0]);
        wobbles.hit([0; 3], north, |_| 0);
        wobbles.tick([0; 3]);
        wobbles.hit([0; 3], west, |_| 0);
        assert_eq!(wobbles.get([0; 3]), [0.0, 4.0]);
        for _ in 0..4 {
            wobbles.tick([0; 3]);
        }
        wobbles.hit([0; 3], west, |_| 0);
        assert_eq!(wobbles.get([0; 3]), [5.0, 0.0]);
    }
}
