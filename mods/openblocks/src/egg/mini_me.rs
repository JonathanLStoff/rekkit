//! The mini me (`EntityMiniMe`): whose it is, and its rest after it has carried them.

/// Whose it is when nobody placed its egg (`TileEntityGoldenEgg.MR_GLITCH`).
pub const NOBODYS: u128 = 0xd4d1_19aa_d410_488a_8734_0053_577d_4a1a;
/// The ticks it rests once its rider has got off.
pub const REST: i32 = 1200;

/// A player, as the originals save one: the name may be missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub id: u128,
    pub name: Option<String>,
}

impl Profile {
    pub fn nobody() -> Self {
        Self {
            id: NOBODYS,
            name: None,
        }
    }

    pub fn is_named(&self, name: &str) -> bool {
        let own = self.name.as_deref();
        own.is_some_and(|own| own.to_lowercase() == name.to_lowercase())
    }
}

/// A UUID as text.
pub fn written(id: u128) -> String {
    let hex = format!("{id:032x}");
    let parts = [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ];
    parts.join("-")
}

/// The UUID a text is, if it is one.
pub fn parsed(text: &str) -> Option<u128> {
    let lengths = text.split('-').map(str::len);
    if !lengths.eq([8, 4, 4, 4, 12]) || !text.is_ascii() {
        return None;
    }
    let hex: String = text.split('-').collect();
    // `from_str_radix` would take a sign.
    let is_hex = hex.bytes().all(|digit| digit.is_ascii_hexdigit());
    is_hex.then(|| u128::from_str_radix(&hex, 16).ok())?
}

/// One tick of its rest: what is left of it, and whether it is ridden now.
pub fn rest(left: i32, was_ridden: bool, is_ridden: bool) -> i32 {
    if was_ridden && !is_ridden {
        REST
    } else {
        left.saturating_sub(1).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_comes_back_from_its_text() {
        let text = "d4d119aa-d410-488a-8734-0053577d4a1a";
        assert_eq!(written(NOBODYS), text);
        assert_eq!(parsed(text), Some(NOBODYS));
        assert_eq!(written(1), "00000000-0000-0000-0000-000000000001");
        for bad in [
            "",
            "d4d119aa",
            "d4d119aad410488a87340053577d4a1a",
            "+4d119aa-d410-488a-8734-0053577d4a1a",
            "g4d119aa-d410-488a-8734-0053577d4a1a",
        ] {
            assert_eq!(parsed(bad), None, "{bad}");
        }
    }

    #[test]
    fn rests_a_minute_when_its_rider_gets_off() {
        assert_eq!(rest(0, false, false), 0);
        assert_eq!(rest(5, false, false), 4);
        assert_eq!(rest(0, true, true), 0);
        assert_eq!(rest(0, true, false), 1200);
        assert_eq!(rest(-5, false, true), 0);
    }

    #[test]
    fn a_name_is_the_same_in_any_case() {
        let profile = Profile {
            id: 1,
            name: Some("Notch".into()),
        };
        assert!(profile.is_named("nOTCH") && !profile.is_named("Notch2"));
        assert!(!Profile::nobody().is_named(""));
    }
}
