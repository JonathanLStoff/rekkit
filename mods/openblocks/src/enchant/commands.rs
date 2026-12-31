//! What `/flimflam` and `/luck` make of their words (`CommandFlimFlam`, `CommandLuck`).

use super::choice::{named, Prank};

pub const INVALID: &str = "openblocks.misc.command.invalid";
pub const NO_PRANK: &str = "openblocks.misc.command.no_flim_flam";

/// The prank `/flimflam` runs: the one of that name, or any, whatever its weight and the
/// settings. There are none while the enchantment is off; an error is a line of the language file.
pub fn prank(
    name: Option<&str>,
    pranks: &'static [Prank],
    below: impl FnOnce(i32) -> i32,
) -> Result<&'static Prank, &'static str> {
    let prank = match name {
        _ if pranks.is_empty() => None,
        Some(name) => named(name),
        None => pranks.get(below(pranks.len() as i32) as usize),
    };
    prank.ok_or(NO_PRANK)
}

/// The names that complete `prefix`.
pub fn completions<'a>(
    prefix: &'a str,
    pranks: &'static [Prank],
) -> impl Iterator<Item = &'static str> + 'a {
    let names = pranks.iter().map(|prank| prank.key);
    names.filter(move |name| name.starts_with(prefix))
}

/// The luck after `/luck` with that amount. The original's number ran over.
pub fn added(luck: i32, amount: &str) -> Result<i32, &'static str> {
    let amount: i32 = amount.parse().map_err(|_| INVALID)?;
    Ok(luck.saturating_add(amount))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enchant::choice::PRANKS;

    #[test]
    fn a_name_must_be_a_whole_one() {
        let named = |name| prank(Some(name), &PRANKS, |_| 0).map(|prank| prank.key);
        assert_eq!(named("bane"), Ok("bane"));
        for wrong in ["ban", "Bane", "", "nonsense"] {
            assert_eq!(named(wrong), Err(NO_PRANK));
        }
    }

    #[test]
    fn without_a_name_it_is_any() {
        for (at, one) in PRANKS.iter().enumerate() {
            let drawn = prank(None, &PRANKS, |bound| {
                assert_eq!(bound, 17);
                at as i32
            });
            assert_eq!(drawn, Ok(one));
        }
    }

    #[test]
    fn there_are_none_while_the_enchantment_is_off() {
        assert_eq!(
            prank(None, &[], |_| panic!("nothing to draw")),
            Err(NO_PRANK)
        );
        assert_eq!(prank(Some("bane"), &[], |_| 0), Err(NO_PRANK));
        assert_eq!(completions("", &[]).count(), 0);
    }

    #[test]
    fn names_are_completed() {
        let of = |prefix| completions(prefix, &PRANKS).collect::<Vec<_>>();
        assert_eq!(
            of("s"),
            ["squid", "sheep-dye", "sound", "snowballs", "skyblock"]
        );
        assert_eq!(of("inv"), ["inventory-shuffle", "invisible-mobs"]);
        assert_eq!(of("").len(), 17);
        assert!(of("x").is_empty());
    }

    #[test]
    fn luck_stays_a_number() {
        assert_eq!(added(5, "-7"), Ok(-2));
        assert_eq!(added(5, "+7"), Ok(12));
        assert_eq!(added(1, "2147483647"), Ok(i32::MAX));
        assert_eq!(added(-1, "-2147483648"), Ok(i32::MIN));
        for wrong in ["", "x", "1.5", "2147483648", "1 "] {
            assert_eq!(added(0, wrong), Err(INVALID));
        }
    }
}
