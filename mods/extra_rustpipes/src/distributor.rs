use crate::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turns {
    pub numbers: [i32; 6],
    pub count: i32,
}

impl Default for Turns {
    fn default() -> Self {
        Self {
            numbers: [1; 6],
            count: 0,
        }
    }
}

impl Turns {
    pub fn open(&self, from: Direction, takes: impl Fn(Direction) -> bool) -> Direction {
        self.first(from, 0, takes)
    }

    pub fn next(&self, from: Direction, takes: impl Fn(Direction) -> bool) -> Direction {
        self.first(from, 1, takes)
    }

    fn first(&self, from: Direction, skip: usize, takes: impl Fn(Direction) -> bool) -> Direction {
        let sides = (skip..skip + 6).map(|step| Direction::ALL[(from as usize + step) % 6]);
        let mut open = sides.filter(|&side| self.numbers[side as usize] > 0 && takes(side));
        open.next().unwrap_or(from)
    }

    pub fn sent(&mut self, side: Direction) -> bool {
        self.count += 1;
        let done = self.count >= self.numbers[side as usize];
        if done {
            self.count = 0;
        }
        done
    }

    pub fn press(&mut self, button: usize) {
        let Some(number) = self.numbers.get_mut(button / 2) else {
            return;
        };
        let by = if button.is_multiple_of(2) { -1 } else { 1 };
        *number = number.saturating_add(by).max(0);
        if self.numbers == [0; 6] {
            self.numbers = [1; 6];
        }
    }
}
