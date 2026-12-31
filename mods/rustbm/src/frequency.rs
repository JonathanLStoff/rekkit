use std::collections::HashMap;

pub type Frequency = u16;

pub type Pos = [i32; 3];

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Listeners {
    by_dimension: HashMap<String, HashMap<Frequency, Vec<Pos>>>,
}

impl Listeners {
    pub fn add(&mut self, dimension: &str, frequency: Frequency, pos: Pos) {
        let list = self
            .by_dimension
            .entry(dimension.to_string())
            .or_default()
            .entry(frequency)
            .or_default();
        if !list.contains(&pos) {
            list.push(pos);
        }
    }

    pub fn remove(&mut self, dimension: &str, frequency: Frequency, pos: Pos) -> bool {
        let Some(by_frequency) = self.by_dimension.get_mut(dimension) else {
            return false;
        };
        let Some(list) = by_frequency.get_mut(&frequency) else {
            return false;
        };
        let before = list.len();
        list.retain(|p| *p != pos);
        let removed = list.len() != before;
        if list.is_empty() {
            by_frequency.remove(&frequency);
        }
        if by_frequency.is_empty() {
            self.by_dimension.remove(dimension);
        }
        removed
    }

    #[must_use]
    pub fn within(
        &self,
        dimension: &str,
        frequency: Frequency,
        center: Pos,
        range: f64,
    ) -> Vec<Pos> {
        let limit = range * range;
        self.by_dimension
            .get(dimension)
            .and_then(|by_frequency| by_frequency.get(&frequency))
            .into_iter()
            .flatten()
            .copied()
            .filter(|p| {
                let d = [0, 1, 2].map(|a| f64::from(p[a] - center[a]));
                d.iter().map(|k| k * k).sum::<f64>() <= limit
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_is_per_frequency_and_inclusive_of_the_range() {
        let mut l = Listeners::default();
        l.add("minecraft:overworld", 7, [3, 0, 4]);
        l.add("minecraft:overworld", 7, [3, 0, 4]);
        l.add("minecraft:overworld", 8, [1, 0, 0]);
        assert_eq!(
            l.within("minecraft:overworld", 7, [0, 0, 0], 5.0),
            vec![[3, 0, 4]]
        );
        assert!(l
            .within("minecraft:overworld", 7, [0, 0, 0], 4.9)
            .is_empty());
        assert!(l.remove("minecraft:overworld", 7, [3, 0, 4]));
        assert!(l
            .within("minecraft:overworld", 7, [0, 0, 0], 5.0)
            .is_empty());
    }
}
