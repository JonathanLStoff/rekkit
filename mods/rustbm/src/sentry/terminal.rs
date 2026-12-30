use super::access::{AccessLevel, UserList};

pub const VISIBLE: usize = 15;

const LONGEST: usize = 23;

const KEPT: usize = 22;

const UNKNOWN: &str = "Unkown Command.";
const RULE: &str = "----------------------";
const HELP_RULE: &str = "-----------------------";

const HELP: [(&str, AccessLevel, &[&str]); 4] = [
    ("get", AccessLevel::None, &["get owner", "get position"]),
    (
        "access",
        AccessLevel::Basic,
        &[
            "access set ~root [pass]",
            "access set username level",
            "access ?",
        ],
    ),
    (
        "users",
        AccessLevel::Admin,
        &["users list", "users add [player]", "users remove [player]"],
    ),
    ("destroy", AccessLevel::Admin, &["destroy"]),
];

#[derive(Clone, Copy)]
pub struct Platform<'a> {
    pub users: &'a UserList,

    pub position: [i32; 3],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action<'a> {
    DestroyPlatform,

    DestroyTurret,

    SetAccess { user: &'a str, level: AccessLevel },

    AddUser(&'a str),

    RemoveUser(&'a str),
}

struct Outcome<'a> {
    lines: Vec<String>,
    action: Option<Action<'a>>,
    handled: bool,
}

impl<'a> Outcome<'a> {
    fn done(lines: Vec<String>, action: Option<Action<'a>>) -> Self {
        Self {
            lines,
            action,
            handled: true,
        }
    }

    fn unhandled(lines: Vec<String>) -> Self {
        Self {
            lines,
            action: None,
            handled: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Get {
    Owner,
    Position,
    Kills,
}

#[derive(Debug, PartialEq, Eq)]
enum AccessWhat<'a> {
    Query,
    Set { user: &'a str, level: &'a str },
}

#[derive(Debug, PartialEq, Eq)]
enum UsersWhat<'a> {
    List,
    Add(&'a str),
    Remove(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
enum Command<'a> {
    Help(Option<&'a str>),
    Get(Option<Get>),
    Access(Option<AccessWhat<'a>>),
    Users(Option<UsersWhat<'a>>),
    Destroy { turret_only: bool },
}

impl<'a> Command<'a> {
    fn parse(words: &[&'a str]) -> Option<Self> {
        let first = *words.first()?;
        let second = words.get(1).copied();
        let is =
            |word: Option<&str>, name: &str| word.is_some_and(|w| w.eq_ignore_ascii_case(name));
        let cmd = if first.eq_ignore_ascii_case("help") {
            Self::Help(second)
        } else if first.eq_ignore_ascii_case("get") {
            Self::Get(if is(second, "owner") {
                Some(Get::Owner)
            } else if is(second, "position") {
                Some(Get::Position)
            } else if is(second, "kills") {
                Some(Get::Kills)
            } else {
                None
            })
        } else if first.eq_ignore_ascii_case("access") {
            Self::Access(match words {
                [_, _, user, level, ..] if is(second, "set") => {
                    Some(AccessWhat::Set { user, level })
                }
                _ if is(second, "?") => Some(AccessWhat::Query),
                _ => None,
            })
        } else if first.eq_ignore_ascii_case("users") {
            Self::Users(match words {
                _ if is(second, "list") => Some(UsersWhat::List),
                [_, _, name, ..] if is(second, "remove") => Some(UsersWhat::Remove(name)),
                [_, _, name, ..] if is(second, "add") => Some(UsersWhat::Add(name)),
                _ => None,
            })
        } else if first.eq_ignore_ascii_case("destroy") {
            Self::Destroy {
                turret_only: words.len() > 1,
            }
        } else {
            return None;
        };
        Some(cmd)
    }

    fn required(&self) -> AccessLevel {
        match self {
            Self::Help(_) | Self::Get(_) => AccessLevel::None,
            Self::Access(_) => AccessLevel::Basic,
            Self::Users(_) | Self::Destroy { .. } => AccessLevel::Admin,
        }
    }

    fn run(self, level: AccessLevel, platform: &Platform<'_>) -> Outcome<'a> {
        match self {
            Self::Help(None) => {
                let mut lines: Vec<String> = vec![
                    RULE.into(),
                    "Listing commands".into(),
                    RULE.into(),
                    "Help command".into(),
                ];
                for (_, need, uses) in HELP {
                    if level >= need {
                        lines.extend(uses.iter().map(|u| String::from(*u)));
                    }
                }
                lines.push(HELP_RULE.into());
                Outcome::done(lines, None)
            }
            Self::Help(Some(topic)) => {
                let mut lines = Vec::new();
                for (prefix, need, uses) in HELP {
                    if level >= need && prefix.eq_ignore_ascii_case(topic) {
                        lines.push(RULE.into());
                        lines.push(format!("{topic} commands"));
                        lines.push(RULE.into());
                        lines.extend(uses.iter().map(|u| String::from(*u)));
                        lines.push(RULE.into());
                    }
                }
                Outcome::done(lines, None)
            }
            Self::Get(Some(Get::Owner)) => {
                let owners: Vec<String> = platform
                    .users
                    .users()
                    .iter()
                    .filter(|u| u.level == AccessLevel::Owner)
                    .map(|u| u.username.clone())
                    .collect();
                if owners.is_empty() {
                    Outcome::done(vec!["No owners".into()], None)
                } else {
                    Outcome::done(owners, None)
                }
            }
            Self::Get(Some(Get::Position)) => {
                let [x, y, z] = platform.position;
                Outcome::done(vec![format!("position: {x}x {y}y {z}z ")], None)
            }
            Self::Get(Some(Get::Kills)) => Outcome::done(vec!["Not yet useable".into()], None),
            Self::Access(Some(AccessWhat::Query)) => Outcome::done(
                vec![format!("Access Level: {}", level.display_name())],
                None,
            ),
            Self::Access(Some(AccessWhat::Set {
                user,
                level: wanted,
            })) if level.is_admin() => set_access(user, wanted, platform),
            Self::Users(Some(UsersWhat::List)) => {
                let mut lines: Vec<String> = vec!["".into(), "Listing Users".into()];
                lines.extend(
                    platform
                        .users
                        .users()
                        .iter()
                        .enumerate()
                        .map(|(i, u)| format!(" {i}) {}", u.username)),
                );
                Outcome::done(lines, None)
            }
            Self::Users(Some(UsersWhat::Add(name))) => {
                Outcome::done(vec![format!("Added: {name}")], Some(Action::AddUser(name)))
            }
            Self::Users(Some(UsersWhat::Remove(name))) => {
                let listed = platform
                    .users
                    .users()
                    .iter()
                    .any(|u| u.username.eq_ignore_ascii_case(name));
                if listed {
                    Outcome::done(
                        vec![format!("Removed: {name}")],
                        Some(Action::RemoveUser(name)),
                    )
                } else {
                    Outcome::done(vec![" User not found.".into()], None)
                }
            }
            Self::Destroy { turret_only: true } => {
                Outcome::done(vec!["Destroyed Turret".into()], Some(Action::DestroyTurret))
            }
            Self::Destroy { turret_only: false } => {
                Outcome::done(Vec::new(), Some(Action::DestroyPlatform))
            }
            _ => Outcome::unhandled(Vec::new()),
        }
    }
}

fn set_access<'a>(user: &'a str, wanted: &str, platform: &Platform<'_>) -> Outcome<'a> {
    if user.eq_ignore_ascii_case("~root") {
        return Outcome::unhandled(vec!["WIP".into()]);
    }
    let current = platform.users.level_of(user);
    let new = AccessLevel::get(wanted);
    let owner_may_change = current != AccessLevel::Owner || owners(platform.users) > 1;
    if current == AccessLevel::None || !owner_may_change || new == AccessLevel::None {
        return Outcome::unhandled(Vec::new());
    }
    Outcome::done(
        vec![format!("{user} set to {}", new.display_name())],
        Some(Action::SetAccess { user, level: new }),
    )
}

fn owners(users: &UserList) -> usize {
    users
        .users()
        .iter()
        .filter(|u| u.level == AccessLevel::Owner)
        .count()
}

fn split(line: &str) -> Vec<&str> {
    let mut words: Vec<&str> = line.split(' ').collect();
    while words.last() == Some(&"") {
        words.pop();
    }
    words
}

#[derive(Debug, Default)]
pub struct Terminal {
    lines: Vec<String>,
    scroll: usize,
}

impl Terminal {
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn scroll(&self) -> usize {
        self.scroll
    }

    pub fn scroll_by(&mut self, delta: isize) {
        self.scroll = self
            .scroll
            .saturating_add_signed(delta)
            .min(self.max_scroll());
    }

    pub fn enter<'a>(
        &mut self,
        sender: &str,
        line: &'a str,
        platform: &Platform<'_>,
    ) -> Option<Action<'a>> {
        if line.is_empty() {
            return None;
        }
        self.push(format!("\u{a7}A{sender}: {line}"));
        let words = split(line);
        if words.is_empty() {
            return None;
        }
        let Some(command) = Command::parse(&words) else {
            self.push(UNKNOWN);
            return None;
        };
        let level = platform.users.level_of(sender);
        if level < command.required() {
            self.push("Access Denied.");
            return None;
        }
        let outcome = command.run(level, platform);
        for text in outcome.lines {
            self.push(text);
        }
        if !outcome.handled {
            self.push(UNKNOWN);
        }
        outcome.action
    }

    fn push(&mut self, text: impl Into<String>) {
        let text: String = text.into();
        let text = if text.chars().count() > LONGEST {
            text.chars().take(KEPT).collect()
        } else {
            text
        };
        self.lines.push(text);
        self.scroll = self.max_scroll();
    }

    fn max_scroll(&self) -> usize {
        self.lines.len().saturating_sub(VISIBLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sentry::access::UserAccess;

    fn users(entries: &[(&str, i32)]) -> UserList {
        UserList::load(
            entries
                .iter()
                .map(|&(name, rank)| UserAccess::load(name.to_owned(), rank)),
        )
    }

    fn platform(users: &UserList) -> Platform<'_> {
        Platform {
            users,
            position: [1, 2, 3],
        }
    }

    #[test]
    fn long_lines_are_cut_to_22() {
        let mut t = Terminal::default();
        t.push("x".repeat(23));
        t.push("y".repeat(24));
        assert_eq!(t.lines()[0].len(), 23);
        assert_eq!(t.lines()[1].len(), 22);
    }

    #[test]
    fn sole_owner_is_not_demoted() {
        let list = users(&[("Ann", 4), ("Bob", 3)]);
        let mut t = Terminal::default();
        assert_eq!(
            t.enter("Bob", "access set Ann basic", &platform(&list)),
            None
        );
        assert_eq!(t.lines().last().map(String::as_str), Some(UNKNOWN));
    }

    #[test]
    fn basic_is_denied_users_and_unknown_for_set() {
        let list = users(&[("Cy", 1)]);
        let mut t = Terminal::default();
        t.enter("Cy", "users list", &platform(&list));
        assert_eq!(t.lines()[1], "Access Denied.");
        t.enter("Cy", "access set Cy admin", &platform(&list));
        assert_eq!(t.lines().last().map(String::as_str), Some(UNKNOWN));
    }
}
