#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tank {
    pub capacity: u32,
    pub fluids: Vec<(String, u32)>,
}

impl Tank {
    pub fn new(capacity: u32) -> Self {
        Self {
            capacity,
            fluids: Vec::new(),
        }
    }

    pub fn total(&self) -> u32 {
        self.fluids
            .iter()
            .fold(0, |sum, (_, amount)| sum.saturating_add(*amount))
    }

    pub fn amount(&self, name: &str) -> u32 {
        self.fluids
            .iter()
            .find(|(fluid, _)| fluid.as_str() == name)
            .map_or(0, |(_, amount)| *amount)
    }

    pub fn fill(&mut self, name: &str, amount: u32) -> u32 {
        let take = amount.min(self.capacity.saturating_sub(self.total()));
        if take == 0 {
            return 0;
        }
        match self
            .fluids
            .iter_mut()
            .find(|(fluid, _)| fluid.as_str() == name)
        {
            Some((_, held)) => *held = held.saturating_add(take),
            None => self.fluids.push((name.to_string(), take)),
        }
        take
    }

    pub fn drain(&mut self, name: Option<&str>, amount: u32) -> Option<(String, u32)> {
        let index = match name {
            Some(wanted) => self
                .fluids
                .iter()
                .position(|(fluid, held)| fluid.as_str() == wanted && *held > 0)?,
            None => {
                if self.fluids.is_empty() {
                    return None;
                }
                0
            }
        };
        let take = amount.min(self.fluids[index].1);
        if take == 0 {
            return None;
        }
        let fluid = self.fluids[index].0.clone();
        self.fluids[index].1 -= take;
        if self.fluids[index].1 == 0 {
            self.fluids.remove(index);
        }
        Some((fluid, take))
    }

    pub fn move_to_bottom(&mut self, index: usize) -> bool {
        if index >= self.fluids.len() {
            return false;
        }
        let entry = self.fluids.remove(index);
        self.fluids.insert(0, entry);
        true
    }
}
