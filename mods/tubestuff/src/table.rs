pub const OUTPUT: usize = 0;

pub const GHOSTS: usize = 9;

pub const INPUT: std::ops::Range<usize> = 10..55;

pub const OVERFLOW: std::ops::Range<usize> = 46..55;

pub const SLOTS: usize = 55;

pub fn face_slots(face: usize) -> Vec<usize> {
    match face {
        0 => OVERFLOW.collect(),
        1 => vec![OUTPUT],
        2 => (10..19).collect(),
        3 => (19..28).collect(),
        4 => (28..37).collect(),
        _ => (37..46).collect(),
    }
}

pub fn plan(
    wanted: &[Option<(&str, u32)>],
    have: &[Option<(&str, u32, u32)>],
) -> Option<Vec<Option<usize>>> {
    let mut taken = vec![0u32; have.len()];
    let mut cells = Vec::with_capacity(wanted.len());
    for cell in wanted {
        let Some((item, damage)) = *cell else {
            cells.push(None);
            continue;
        };
        let slot = have.iter().zip(&taken).position(|(stack, &used)| {
            stack.is_some_and(|(id, dmg, count)| id == item && dmg == damage && used < count)
        })?;
        taken[slot] += 1;
        cells.push(Some(slot));
    }
    Some(cells)
}
