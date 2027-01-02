//! The assembler chamber: a box of walls and vents around pattern providers, whose processors craft
//! (`TileAssembler`, `AssemblerCluster`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Wall,
    Vent,
    /// A crafting processor.
    Processor,
    /// A pattern provider.
    Provider,
}

pub type Pos = [i32; 3];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chamber {
    pub min: Pos,
    pub max: Pos,
    pub providers: Vec<Pos>,
    /// Walls, vents and processors.
    pub shell: Vec<Pos>,
    /// One, and one more for each processor.
    pub processors: i64,
}

/// The box around `start`: first down on x, y and z from it, then up.
fn bounds(start: Pos, part: &dyn Fn(Pos) -> Option<Part>) -> (Pos, Pos) {
    let walk = |step: i32| {
        let mut at = start;
        for axis in 0..3 {
            loop {
                let mut next = at;
                next[axis] += step;
                if part(next).is_none() {
                    break;
                }
                at = next;
            }
        }
        at
    };
    (walk(-1), walk(1))
}

fn cells(min: Pos, max: Pos) -> impl Iterator<Item = Pos> {
    (min[0]..=max[0]).flat_map(move |x| {
        (min[1]..=max[1]).flat_map(move |y| (min[2]..=max[2]).map(move |z| [x, y, z]))
    })
}

/// The chamber that the block at `start` belongs to: walls on every edge, vents on every side, inside providers and
/// processors, at least one provider, and nothing of another chamber against it.
pub fn chamber(start: Pos, part: &dyn Fn(Pos) -> Option<Part>) -> Option<Chamber> {
    let (min, max) = bounds(start, part);
    if (0..3).any(|i| max[i] - min[i] < 2) {
        return None;
    }
    let mut found = Chamber {
        min,
        max,
        processors: 1,
        ..Chamber::default()
    };
    for at in cells(min, max) {
        let outer = (0..3).filter(|i| at[*i] == min[*i] || at[*i] == max[*i]);
        match (outer.count(), part(at)?) {
            (0, Part::Provider) => {
                found.providers.push(at);
                continue;
            }
            (0, Part::Processor) => found.processors += 1,
            (0, Part::Wall | Part::Vent) | (1, Part::Vent) | (2.., Part::Wall) => {}
            _ => return None,
        }
        found.shell.push(at);
    }
    let around = cells(min.map(|v| v - 1), max.map(|v| v + 1));
    let mut around = around.filter(|at| (0..3).any(|i| at[i] < min[i] || at[i] > max[i]));
    let alone = !around.any(|at| part(at).is_some_and(|p| p != Part::Provider));
    (alone && !found.providers.is_empty()).then_some(found)
}

/// Which processors of a chamber are busy: a craft keeps one for four ticks.
#[derive(Debug, Clone, Default)]
pub struct Processors {
    pub all: i64,
    busy: i64,
    done: [i64; 4],
}

impl Processors {
    /// Those that finish in this tick; each costs 3 units, else none is freed.
    pub fn finishing(&self) -> i64 {
        self.done[0]
    }

    pub fn cycle(&mut self) {
        self.busy -= self.done[0];
        self.done.rotate_left(1);
        self.done[3] = 0;
    }

    pub fn start(&mut self) -> bool {
        let free = self.all > self.busy;
        if free {
            self.busy += 1;
            self.done[3] += 1;
        }
        free
    }
}
