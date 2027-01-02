use std::collections::HashMap;

pub const OPERATOR_LEVEL: u8 = 2;

pub const DAY_LENGTH: i64 = 24000;
pub const NIGHT_TIME: i64 = 12500;
pub const METEOR_HEIGHT: f64 = 500.0;

pub fn toggle(current: bool, word: Option<&str>) -> Option<bool> {
    match word {
        None => Some(!current),
        Some("true") => Some(true),
        Some("false") => Some(false),
        Some(_) => None,
    }
}

pub fn time_value(word: &str) -> Option<i64> {
    match word {
        "day" => Some(0),
        "night" => Some(NIGHT_TIME),
        _ => word.parse::<i64>().ok(),
    }
}

pub fn time_apply(verb: &str, current: i64, value: i64) -> Option<i64> {
    match verb {
        "set" => Some(value.rem_euclid(DAY_LENGTH)),
        "add" => Some((current + value).rem_euclid(DAY_LENGTH)),
        _ => None,
    }
}

pub fn meteor_start(at: [f64; 3], top: i32) -> [f64; 3] {
    [
        at[0],
        (at[1] + METEOR_HEIGHT).min(f64::from(top) - 1.0),
        at[2],
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gate {
    Entry,
    Depart,
}

pub fn gate(word: &str) -> Option<Gate> {
    match word {
        "entry" => Some(Gate::Entry),
        "depart" => Some(Gate::Depart),
        _ => None,
    }
}

pub fn permit(word: &str) -> Option<bool> {
    match word {
        "permit" => Some(true),
        "restrict" => Some(false),
        _ => None,
    }
}

#[derive(Default)]
pub struct Rules {
    map: HashMap<(u128, Gate, String), bool>,
}

impl Rules {
    pub fn set(&mut self, player: u128, gate: Gate, scope: &str, allowed: bool) {
        self.map.insert((player, gate, scope.to_owned()), allowed);
    }

    pub fn listed(&self, player: Option<u128>, name: &dyn Fn(u128) -> String) -> Vec<String> {
        let mut lines: Vec<String> = self
            .map
            .iter()
            .filter(|((who, _, _), _)| player.is_none_or(|wanted| wanted == *who))
            .map(|((who, gate, scope), allowed)| {
                let gate = match gate {
                    Gate::Entry => "entry",
                    Gate::Depart => "depart",
                };
                let mode = if *allowed { "permit" } else { "restrict" };
                format!("{} {gate} {scope} {mode}", name(*who))
            })
            .collect();
        lines.sort();
        lines
    }

    pub fn allowed(&self, player: u128, gate: Gate, dimension: &str) -> bool {
        let lookup = |scope: &str| self.map.get(&(player, gate, scope.to_owned())).copied();
        lookup(dimension).or_else(|| lookup("all")).unwrap_or(true)
    }
}
