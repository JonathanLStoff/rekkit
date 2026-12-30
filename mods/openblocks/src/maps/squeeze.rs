//! Bytes with their runs made short. A map is mostly runs: water, flat ground, and a whole layer of
//! nothing on dry land.

/// From this value on a control byte stands for a run.
const RUN: u8 = 128;
/// The shortest run worth a control byte.
const SHORTEST: usize = 3;
const LONGEST_RUN: usize = SHORTEST + 127;
const LONGEST_PLAIN: usize = 128;

pub fn squeeze(data: &[u8]) -> Vec<u8> {
    let mut squeezed = Vec::new();
    let mut plain = 0;
    let mut at = 0;
    while at < data.len() {
        let same = data[at..].iter().take(LONGEST_RUN);
        let run = same.take_while(|byte| **byte == data[at]).count();
        if run < SHORTEST {
            at += run;
            continue;
        }
        put_plain(&mut squeezed, &data[plain..at]);
        squeezed.extend([RUN + (run - SHORTEST) as u8, data[at]]);
        at += run;
        plain = at;
    }
    put_plain(&mut squeezed, &data[plain..]);
    squeezed
}

fn put_plain(squeezed: &mut Vec<u8>, data: &[u8]) {
    for part in data.chunks(LONGEST_PLAIN) {
        squeezed.push((part.len() - 1) as u8);
        squeezed.extend(part);
    }
}

/// None if it is damaged or holds more than `most` bytes.
pub fn unsqueeze(mut squeezed: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    while let Some((&control, rest)) = squeezed.split_first() {
        if control >= RUN {
            let (&byte, rest) = rest.split_first()?;
            let run = usize::from(control - RUN) + SHORTEST;
            data.resize(data.len() + run, byte);
            squeezed = rest;
        } else {
            let (plain, rest) = rest.split_at_checked(usize::from(control) + 1)?;
            data.extend(plain);
            squeezed = rest;
        }
        if data.len() > most {
            return None;
        }
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_comes_back_as_it_was() {
        let mut mixed = vec![0; 1000];
        mixed.extend(0..=255);
        mixed.extend([1, 1, 2, 2, 2, 3, 3, 3, 3, 4]);
        for data in [
            vec![],
            vec![7],
            vec![7, 7],
            vec![5; 130],
            vec![5; 131],
            mixed,
        ] {
            assert_eq!(unsqueeze(&squeeze(&data), data.len()), Some(data));
        }
    }

    #[test]
    fn a_layer_of_nothing_is_small() {
        assert!(squeeze(&[0; 12_289]).len() < 200);
    }

    #[test]
    fn a_damaged_or_too_long_one_is_none() {
        assert_eq!(unsqueeze(&[200], 1000), None);
        assert_eq!(unsqueeze(&[5, 1, 2], 1000), None);
        assert_eq!(unsqueeze(&squeeze(&[0; 100]), 99), None);
    }
}
