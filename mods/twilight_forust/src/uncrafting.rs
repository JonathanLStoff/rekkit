pub const LEVEL_PER_PART: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoRecipe,
    TooFew,
    Modified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub item: String,
    pub damageable: bool,
}

pub struct Outcome {
    pub returned: Vec<Option<Part>>,
    pub cost: i32,
}

pub fn uncraft(
    grid: &[Option<Part>],
    made: u32,
    held: u32,
    wear_permille: u32,
    modified: bool,
    assembly_empty: bool,
) -> Result<Outcome, Refusal> {
    if grid.iter().all(Option::is_none) || made == 0 {
        return Err(Refusal::NoRecipe);
    }
    if held < made {
        return Err(Refusal::TooFew);
    }
    if modified {
        return Err(Refusal::Modified);
    }
    let damageable = grid.iter().flatten().filter(|part| part.damageable).count();
    let lost = (damageable as u32 * wear_permille.min(1000)).div_ceil(1000) as usize;
    let mut to_lose = lost;
    let returned: Vec<Option<Part>> = grid
        .iter()
        .map(|slot| match slot {
            Some(part) if part.damageable && to_lose > 0 => {
                to_lose -= 1;
                None
            }
            other => other.clone(),
        })
        .collect();
    let cost = if assembly_empty {
        returned
            .iter()
            .flatten()
            .filter(|part| part.damageable)
            .count() as i32
            * LEVEL_PER_PART
    } else {
        0
    };
    Ok(Outcome { returned, cost })
}

pub fn recraft_cost(parts_used: usize, enchant_count: usize) -> i32 {
    (1 + parts_used + enchant_count).max(1) as i32
}
