use std::collections::HashMap;

pub const HIGHER: f64 = 1.2;
pub const EYES: f64 = 1.62;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Out {
    pub day: i32,
    pub deployed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub alive: bool,
    pub holds_it: bool,
    pub beside_it: bool,
    pub on_ground: bool,
    pub in_water: bool,
    pub sleeping: bool,
}

impl Owner {
    pub fn keeps_it(&self) -> bool {
        self.alive && self.holds_it && self.beside_it
    }

    pub fn flies(&self) -> bool {
        !self.on_ground && !self.in_water && !self.sleeping
    }
}

pub fn over([x, y, z]: [f64; 3]) -> [f64; 3] {
    [x, y + HIGHER, z]
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
    way: [f32; 2],
    still: u8,
}

impl Turn {
    const RESTS: u8 = 4;

    pub fn rests(&mut self, way: [f32; 2]) -> bool {
        self.still = if self.way == way {
            self.still.saturating_add(1)
        } else {
            0
        };
        self.way = way;
        self.still >= Self::RESTS
    }
}

pub fn same_way(a: [f32; 2], b: [f32; 2]) -> bool {
    a.iter()
        .zip(b)
        .all(|(a, b)| ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() < 0.01)
}

#[derive(Clone, Debug)]
pub struct Gliders<G>(HashMap<u128, G>);

impl<G> Default for Gliders<G> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<G: Copy + PartialEq> Gliders<G> {
    pub fn of(&self, player: u128) -> Option<G> {
        self.0.get(&player).copied()
    }

    pub fn put(&mut self, player: u128, glider: G) -> Option<G> {
        self.0.insert(player, glider)
    }

    pub fn take(&mut self, player: u128) -> Option<G> {
        self.0.remove(&player)
    }

    pub fn has(&self, glider: G) -> bool {
        self.0.values().any(|&one| one == glider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLYING: Owner = Owner {
        alive: true,
        holds_it: true,
        beside_it: true,
        on_ground: false,
        in_water: false,
        sleeping: false,
    };

    #[test]
    fn it_lasts_while_held_by_the_living_in_one_world() {
        assert!(FLYING.keeps_it());
        for ended in [
            Owner {
                alive: false,
                ..FLYING
            },
            Owner {
                holds_it: false,
                ..FLYING
            },
            Owner {
                beside_it: false,
                ..FLYING
            },
        ] {
            assert!(!ended.keeps_it());
        }
    }

    #[test]
    fn it_flies_in_the_air_only() {
        assert!(FLYING.flies());
        for still in [
            Owner {
                on_ground: true,
                ..FLYING
            },
            Owner {
                in_water: true,
                ..FLYING
            },
            Owner {
                sleeping: true,
                ..FLYING
            },
        ] {
            assert!(!still.flies() && still.keeps_it());
        }
    }

    #[test]
    fn a_player_has_one_and_none_after_it_ended() {
        let mut gliders = Gliders::default();
        assert_eq!(gliders.put(1, 'a'), None);
        assert_eq!(gliders.put(1, 'b'), Some('a'));
        assert!(gliders.has('b') && !gliders.has('a'));
        assert_eq!((gliders.of(1), gliders.of(2)), (Some('b'), None));
        assert_eq!(gliders.take(1), Some('b'));
        assert_eq!((gliders.of(1), gliders.take(1)), (None, None));
    }

    #[test]
    fn a_player_rests_after_a_few_ticks_of_looking_one_way() {
        let mut turn = Turn::default();
        let mut rests = |way| turn.rests(way);
        assert!(!rests([10.0, 5.0]));
        assert_eq!(
            [0; 4].map(|_| rests([10.0, 5.0])),
            [false, false, false, true]
        );
        assert!(rests([10.0, 5.0]));
        assert!(!rests([10.0, 6.0]) && !rests([10.0, 6.0]));
    }

    #[test]
    fn a_whole_turn_is_no_turn() {
        assert!(same_way([-180.0, 3.0], [180.0, 3.0]));
        assert!(same_way([370.0, 0.0], [10.0, 0.0]));
        assert!(!same_way([10.0, 0.0], [10.0, 1.0]));
        assert!(!same_way([0.0, 0.0], [180.0, 0.0]));
    }

    #[test]
    fn it_is_over_its_player() {
        assert_eq!(over([1.0, 2.0, 3.0]), [1.0, 3.2, 3.0]);
    }
}
