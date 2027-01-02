use std::cmp::Reverse;

use crate::age::builder::AgeBuilder;
use crate::age::spec::Effect;

use super::providers::PROVIDERS;

pub fn total(levels: &[u32]) -> i32 {
    levels
        .iter()
        .zip(PROVIDERS.iter())
        .map(|(&level, provider)| level as i32 * provider.stabilization)
        .sum()
}

fn eligible(score: i32, index: usize, levels: &[u32]) -> bool {
    let provider = &PROVIDERS[index];
    let under_max = match provider.max_level {
        Some(max) => levels[index] < max,
        None => true,
    };
    score >= provider.minimum && under_max
}

pub fn add_effects(
    score: i32,
    levels: &mut [u32],
    random: &mut dyn FnMut(u32) -> u32,
) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..PROVIDERS.len())
        .filter(|&i| eligible(score, i, &levels[..]))
        .collect();
    let mut added = Vec::new();
    while total(levels) < score && !pool.is_empty() {
        let pick = random(pool.len() as u32) as usize;
        let index = pool[pick];
        let deficit = score - total(levels);
        if PROVIDERS[index].stabilization / 4 > deficit {
            pool.swap_remove(pick);
            continue;
        }
        levels[index] += 1;
        added.push(index);
        if !eligible(score, index, levels) {
            pool.retain(|&i| i != index);
        }
    }
    added
}

pub fn remove_effects(score: i32, levels: &mut [u32]) -> Vec<usize> {
    let mut removed = Vec::new();
    loop {
        let overflow = total(levels) - score;
        if overflow <= 0 {
            break;
        }
        let Some(index) = (0..PROVIDERS.len())
            .filter(|&i| levels[i] > 0)
            .max_by_key(|&i| (PROVIDERS[i].stabilization, Reverse(i)))
        else {
            break;
        };
        if overflow < PROVIDERS[index].stabilization {
            break;
        }
        levels[index] -= 1;
        removed.push(index);
    }
    removed
}

pub fn choose(seed: i64, score: i32) -> Vec<u32> {
    let mut builder = AgeBuilder::new(seed);
    let mut levels = vec![0; PROVIDERS.len()];
    add_effects(score, &mut levels, &mut |n| builder.below(n));
    remove_effects(score, &mut levels);
    levels
}

pub fn effects(levels: &[u32]) -> Vec<Effect> {
    levels
        .iter()
        .enumerate()
        .filter(|&(_, &level)| level > 0)
        .map(|(index, &level)| Effect::Provider {
            id: PROVIDERS[index].id.to_string(),
            level: level as i32,
        })
        .collect()
}
