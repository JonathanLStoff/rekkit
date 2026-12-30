//! The book over the auto enchanting table (`handleBookRotation`,
//! `TileEntityAutoEnchantmentTableRenderer`, `ModelBook`).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How the book lies and moves; the names are those of what it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Book {
    ticks: i32,
    page: f32,
    last_page: f32,
    wanted_page: f32,
    page_speed: f32,
    open: f32,
    last_open: f32,
    turn: f32,
    last_turn: f32,
    wanted_turn: f32,
}

fn wrap(turn: f32) -> f32 {
    let turn = (turn + PI).rem_euclid(TAU) - PI;
    turn.clamp(-PI, PI)
}

impl Book {
    /// A tick. `reader` is how far east and south of the table's middle the nearest player in
    /// reach stands; `roll(n)` gives a chance number below `n`.
    pub fn tick(&mut self, reader: Option<[f64; 2]>, mut roll: impl FnMut(i32) -> i32) {
        self.last_open = self.open;
        self.last_turn = self.turn;
        if let Some([east, south]) = reader {
            self.wanted_turn = south.atan2(east) as f32;
            self.open += 0.1;
            if self.open < 0.5 || roll(40) == 0 {
                self.wanted_page += other_page(&mut roll) as f32;
            }
        } else {
            self.wanted_turn += 0.02;
            self.open -= 0.1;
        }
        self.turn = wrap(self.turn);
        self.wanted_turn = wrap(self.wanted_turn);
        self.turn += wrap(self.wanted_turn - self.turn) * 0.4;
        self.open = self.open.clamp(0.0, 1.0);
        self.ticks = self.ticks.wrapping_add(1);
        self.last_page = self.page;
        let speed = ((self.wanted_page - self.page) * 0.4).clamp(-0.2, 0.2);
        self.page_speed += (speed - self.page_speed) * 0.9;
        self.page += self.page_speed;
    }

    /// How it is seen `partial` of a tick after its last one.
    pub fn seen(&self, partial: f32) -> Pose {
        let between = |last: f32, now: f32| last + (now - last) * partial;
        let time = self.ticks as f32 + partial;
        let page = between(self.last_page, self.page);
        let flip = |ahead: f32| {
            let page = page + ahead;
            ((page - page.floor()) * 1.6 - 0.3).clamp(0.0, 1.0)
        };
        Pose {
            height: 0.75 + 0.1 + (time * 0.1).sin() * 0.01,
            turn: self.last_turn + wrap(self.turn - self.last_turn) * partial,
            spread: ((time * 0.02).sin() * 0.1 + 1.25) * between(self.last_open, self.open),
            flips: [flip(0.25), flip(0.75)],
        }
    }
}

/// How many pages on or back the book leafs: never none.
fn other_page(roll: &mut impl FnMut(i32) -> i32) -> i32 {
    // The original rolls until it is another one. A chance that never gives one ends here.
    (0..64)
        .map(|_| roll(4) - roll(4))
        .find(|by| *by != 0)
        .unwrap_or(1)
}

/// What the book looks like at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Of its middle over the block's foot, in blocks.
    height: f32,
    turn: f32,
    /// How far each half is open, as an angle.
    spread: f32,
    flips: [f32; 2],
}

/// A part of the model: its box and where that is on the texture, in pixels, and how it is
/// placed: moved by `pivot` after it turned about its own upright axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    pivot: [f32; 3],
    turn: f32,
}

/// The original's covers and leaves have no thickness; the game's own book has this.
const THIN: f32 = 0.005;

impl Pose {
    /// The covers, the back, the pages and the two leaves that flip.
    pub fn parts(&self) -> [Part; 7] {
        let open = self.spread;
        let inside = [open.sin(), 0.0, 0.0];
        let part = |at, size, offset, pivot, turn| Part {
            at,
            size,
            offset,
            pivot,
            turn,
        };
        let cover = [6.0, 10.0, THIN];
        let pages = [5.0, 8.0, 1.0];
        let leaf = |flip: f32| {
            let turn = open - open * 2.0 * flip;
            let size = [5.0, 8.0, THIN];
            part([0.0, -4.0, 0.0], size, [24.0, 10.0], inside, turn)
        };
        let [first, second] = self.flips;
        [
            part(
                [-6.0, -5.0, -THIN],
                cover,
                [0.0, 0.0],
                [0.0, 0.0, -1.0],
                PI + open,
            ),
            part(
                [0.0, -5.0, -THIN],
                cover,
                [16.0, 0.0],
                [0.0, 0.0, 1.0],
                -open,
            ),
            part(
                [-1.0, -5.0, 0.0],
                [2.0, 10.0, THIN],
                [12.0, 0.0],
                [0.0; 3],
                FRAC_PI_2,
            ),
            part([0.0, -4.0, -0.99], pages, [0.0, 10.0], inside, open),
            part([0.0, -4.0, -0.01], pages, [12.0, 10.0], inside, -open),
            leaf(first),
            leaf(second),
        ]
    }

    /// Where a point of a part, in blocks, is in the table's block.
    pub fn place(&self, part: &Part, point: [f32; 3]) -> [f32; 3] {
        let turned = about_y(point, part.turn);
        let [x, y, z] = std::array::from_fn(|i| turned[i] + part.pivot[i] / 16.0);
        // Laid back until it nearly lies.
        let (sin, cos) = 80_f32.to_radians().sin_cos();
        let laid = [x * cos - y * sin, x * sin + y * cos, z];
        let [x, y, z] = about_y(laid, -self.turn);
        [x + 0.5, y + self.height, z + 0.5]
    }
}

fn about_y([x, y, z]: [f32; 3], turn: f32) -> [f32; 3] {
    let (sin, cos) = turn.sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chance numbers that go round.
    fn rolls() -> impl FnMut(i32) -> i32 {
        let mut last = 0;
        move |n| {
            last += 7;
            last % n
        }
    }

    fn after(ticks: usize, reader: Option<[f64; 2]>) -> Book {
        let (mut book, mut roll) = (Book::default(), rolls());
        for _ in 0..ticks {
            book.tick(reader, &mut roll);
        }
        book
    }

    #[test]
    fn it_opens_in_ten_ticks_and_shuts_again() {
        let mut book = after(5, Some([1.0, 0.0]));
        assert!((book.open - 0.5).abs() < 1e-5);
        for _ in 0..5 {
            book.tick(Some([1.0, 0.0]), |_| 1);
        }
        assert_eq!(book.open, 1.0);
        for _ in 0..11 {
            book.tick(None, |_| 1);
        }
        assert_eq!((book.open, book.seen(1.0).spread), (0.0, 0.0));
    }

    #[test]
    fn it_turns_to_its_reader() {
        for reader in [[2.0, 0.0], [0.0, 2.0], [-2.0, 0.1], [0.0, -2.0]] {
            let pose = after(40, Some(reader)).seen(1.0);
            // The foot of its pages points at the reader: they read it the right way up.
            let back = pose.parts()[2];
            let [top, foot] = [0.3, -0.3].map(|y| pose.place(&back, [0.0, y, 0.0]));
            let towards = [foot[0] - top[0], foot[2] - top[2]].map(f64::from);
            let along = towards[0] * reader[0] + towards[1] * reader[1];
            let across = towards[0] * reader[1] - towards[1] * reader[0];
            assert!(
                along > 0.0 && across.abs() < 1e-3,
                "{reader:?}: {towards:?}"
            );
        }
    }

    #[test]
    fn alone_it_turns_slowly_and_stays_within_a_turn() {
        let mut book = Book::default();
        for _ in 0..5_000 {
            book.tick(None, |_| 0);
            assert!(book.turn.abs() < 4.0);
        }
        let (now, next) = (book.seen(0.0).turn, book.seen(1.0).turn);
        assert!((next - now - 0.02).abs() < 1e-3);
    }

    #[test]
    fn it_leafs_while_it_opens() {
        let book = after(4, Some([1.0, 0.0]));
        assert!(book.wanted_page != 0.0 && book.page != 0.0);
        let mut stuck = Book::default();
        stuck.tick(Some([1.0, 0.0]), |_| 0);
        assert_eq!(stuck.wanted_page, 1.0);
    }

    #[test]
    fn it_floats_over_the_table_open_or_shut() {
        for book in [Book::default(), after(40, Some([1.0, 1.0]))] {
            let pose = book.seen(0.5);
            for part in pose.parts() {
                for corner in 0..8 {
                    let corner = std::array::from_fn(|i| {
                        let far = if corner >> i & 1 == 1 {
                            part.size[i]
                        } else {
                            0.0
                        };
                        (part.at[i] + far) / 16.0
                    });
                    let [x, y, z] = pose.place(&part, corner);
                    assert!(y > 0.75 && y < 1.4, "{y}");
                    assert!([x, z].iter().all(|v| (-0.1..1.1).contains(v)));
                }
            }
        }
    }

    #[test]
    fn a_shut_book_is_flat() {
        let pose = Book::default().seen(0.0);
        assert_eq!(pose.spread, 0.0);
        assert!(pose.parts().iter().all(|part| part.pivot[0] == 0.0));
    }
}
