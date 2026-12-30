//! The worktable (`TileWorktable`, `RecipeMemory`): its memory of recipes and what it takes from its storage.

use serde::{Deserialize, Serialize};

pub const STORAGE: usize = 18;
pub const MEMORY: usize = 9;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memo {
    /// Nine item ids, "" for an empty cell.
    pub grid: Vec<String>,
    pub output: (String, u32),
    pub locked: bool,
    pub last_used: i64,
}

/// What the block saves beside its storage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Worktable {
    /// The ghost grid.
    pub grid: Vec<String>,
    /// What the grid makes.
    pub product: Option<(String, u32)>,
    pub memory: Vec<Memo>,
}

impl Worktable {
    /// After a craft: the same output is replaced where it stands, a full memory drops its oldest unlocked.
    pub fn memorize(&mut self, now: i64, grid: Vec<String>, output: (String, u32)) {
        let mut memo = Memo {
            grid,
            output,
            locked: false,
            last_used: now,
        };
        if let Some(old) = self.memory.iter_mut().find(|m| m.output.0 == memo.output.0) {
            memo.locked = old.locked;
            *old = memo;
            return;
        }
        if self.memory.len() >= MEMORY {
            // Ties go to the later entry.
            let unlocked = self
                .memory
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, m)| !m.locked);
            let Some((oldest, _)) = unlocked.min_by_key(|(_, m)| m.last_used) else {
                return;
            };
            self.memory.remove(oldest);
        }
        self.memory.push(memo);
    }

    pub fn toggle_lock(&mut self, at: usize) {
        if let Some(memo) = self.memory.get_mut(at) {
            memo.locked = !memo.locked;
        }
    }

    /// Puts a remembered grid back; false for an empty place.
    pub fn recall(&mut self, at: usize) -> bool {
        let Some(memo) = self.memory.get(at) else {
            return false;
        };
        self.grid.clone_from(&memo.grid);
        true
    }
}

/// The ids used and, for each cell, the storage slot one item comes from: the cell's own item first, else any
/// that still makes the result (the ore dictionary of `getCraftRecipe`).
pub fn gather(
    grid: &[String],
    storage: &[(String, u32)],
    mut makes: impl FnMut(&[String]) -> bool,
) -> Option<(Vec<String>, Vec<Option<usize>>)> {
    let mut left: Vec<u32> = storage.iter().map(|(_, count)| *count).collect();
    let mut used = grid.to_vec();
    let mut from = vec![None; grid.len()];
    for (cell, wanted) in grid.iter().enumerate().filter(|(_, id)| !id.is_empty()) {
        let exact = (0..storage.len()).find(|&i| left[i] > 0 && storage[i].0 == *wanted);
        let at = exact.or_else(|| {
            (0..storage.len()).find(|&i| {
                left[i] > 0 && {
                    used[cell].clone_from(&storage[i].0);
                    makes(&used)
                }
            })
        })?;
        used[cell].clone_from(&storage[at].0);
        left[at] -= 1;
        from[cell] = Some(at);
    }
    makes(&used).then_some((used, from))
}
