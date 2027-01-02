const PREFIX: &str = "inventory-";
const SUFFIX: &str = ".dat";

const LONGEST: usize = 200;

pub const KEPT: usize = 2048;

pub const MOST: usize = 64 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Death,
    Grave,
    Command,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Death => "death",
            Self::Grave => "grave",
            Self::Command => "command",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(String);

impl Id {
    pub fn parse(text: &str) -> Option<Self> {
        let text = match text.get(..PREFIX.len()) {
            Some(start) if start.eq_ignore_ascii_case(PREFIX) => &text[PREFIX.len()..],
            _ => text,
        };
        let end = text.len().saturating_sub(SUFFIX.len());
        let text = match text.get(end..) {
            Some(rest) if rest.eq_ignore_ascii_case(SUFFIX) => &text[..end],
            _ => text,
        };
        let is_safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
        let is_id = !text.is_empty() && text.len() <= LONGEST && text.chars().all(is_safe);
        is_id.then(|| Self(text.to_owned()))
    }

    pub fn of_file(name: &str) -> Option<Self> {
        let id = Self::parse(name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?)?;
        (id.file() == name).then_some(id)
    }

    pub fn new(player: &str, millis: i64, kind: Kind, number: u32) -> Self {
        let is_safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
        let safe = |c| if is_safe(c) { c } else { '_' };
        let player: String = player.chars().take(LONGEST / 2).map(safe).collect();
        let kind = kind.name();
        Self(format!("{player}-{}-{kind}-{number}", date(millis)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn file(&self) -> String {
        format!("{PREFIX}{}{SUFFIX}", self.0)
    }
}

fn date(millis: i64) -> String {
    let seconds = millis.div_euclid(1000);
    let (days, second) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    let (hour, minute) = (second / 3600, second / 60 % 60);
    let second = second % 60;
    format!("{year:04}-{month:02}-{day:02}_{hour:02}.{minute:02}.{second:02}")
}

pub fn surplus(mut files: Vec<(u64, Id)>) -> Vec<Id> {
    files.sort_by(|a, b| b.cmp(a));
    let oldest = files.split_off(files.len().min(KEPT));
    oldest.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Option<String> {
        Id::parse(text).map(|id| id.0)
    }

    #[test]
    fn a_date_is_that_of_the_calendar() {
        assert_eq!(date(0), "1970-01-01_00.00.00");
        assert_eq!(date(951_782_399_999), "2000-02-28_23.59.59");
        assert_eq!(date(951_782_400_000), "2000-02-29_00.00.00");
        assert_eq!(date(951_868_800_000), "2000-03-01_00.00.00");
        assert_eq!(date(1_798_675_199_000), "2026-12-30_23.59.59");
        assert_eq!(date(-1), "1969-12-31_23.59.59");
    }

    #[test]
    fn a_name_says_who_when_and_why() {
        let id = Id::new("Notch", 0, Kind::Death, 0);
        assert_eq!(id.file(), "inventory-Notch-1970-01-01_00.00.00-death-0.dat");
        assert_eq!(Id::of_file(&id.file()), Some(id));
    }

    #[test]
    fn an_odd_player_name_makes_a_plain_file_name() {
        for player in ["../../ops", "C:\\x", "Ünal ✝", "a\0b", "", "CON", "."] {
            let id = Id::new(player, 0, Kind::Grave, 3);
            assert_eq!(Id::parse(id.as_str()).as_ref(), Some(&id), "{player}");
            assert_eq!(Id::of_file(&id.file()).as_ref(), Some(&id), "{player}");
        }
        let long = Id::new(&"x".repeat(5000), 0, Kind::Command, 0);
        assert!(long.as_str().len() < LONGEST);
    }

    #[test]
    fn the_name_of_the_file_is_an_id_too() {
        let plain = Some("Notch-1".to_owned());
        assert_eq!(id("Notch-1"), plain);
        assert_eq!(id("inventory-Notch-1.dat"), plain);
        assert_eq!(id("INVENTORY-Notch-1.DAT"), plain);
    }

    #[test]
    fn an_id_never_leads_out_of_the_folder() {
        let bad = [
            "../level",
            "..\\level",
            "/etc/passwd",
            "C:x",
            "a/b",
            "a b",
            "ä",
            "a\0",
            "",
            "inventory-.dat",
            "inventory-../x.dat",
        ];
        for text in bad {
            assert_eq!(id(text), None, "{text:?}");
        }
        assert_eq!(id(&"x".repeat(LONGEST + 1)), None);
        assert_eq!(Id::parse("..").unwrap().file(), "inventory-...dat");
    }

    #[test]
    fn other_files_of_the_folder_are_not_of_the_store() {
        for name in [
            "map_1.dat",
            "inventory-a.txt",
            "Inventory-a.dat",
            "inventory-inventory-a.dat",
        ] {
            assert_eq!(Id::of_file(name), None, "{name}");
        }
    }

    #[test]
    fn the_oldest_files_go_first() {
        let file = |age: u64| (age, Id(format!("n{age}")));
        assert!(surplus((0..KEPT as u64).map(file).collect()).is_empty());
        let gone = surplus((0..KEPT as u64 + 2).map(file).collect());
        assert!(gone == [Id("n1".into()), Id("n0".into())]);
    }
}
