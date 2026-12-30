#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AccessLevel {
    None,

    Basic,

    User,

    Admin,

    Owner,
}

const TABLE: [(AccessLevel, &str, &str); 5] = [
    (AccessLevel::None, "NONE", "None"),
    (AccessLevel::Basic, "BASIC", "Basic"),
    (AccessLevel::User, "USER", "Standard"),
    (AccessLevel::Admin, "ADMIN", "Admin"),
    (AccessLevel::Owner, "OWNER", "Owner"),
];

pub const NBT_USERNAME: &str = "username";

pub const NBT_ID: &str = "ID";

impl AccessLevel {
    pub fn display_name(self) -> &'static str {
        TABLE[self as usize].2
    }

    pub const fn ordinal(self) -> i32 {
        self as i32
    }

    pub fn get(name: &str) -> Self {
        TABLE
            .iter()
            .find(|(_, id, shown)| {
                id.eq_ignore_ascii_case(name) || shown.eq_ignore_ascii_case(name)
            })
            .map_or(Self::None, |(level, _, _)| *level)
    }

    pub fn from_ordinal(rank: i32) -> Self {
        usize::try_from(rank)
            .ok()
            .and_then(|i| TABLE.get(i))
            .map_or(Self::None, |(level, _, _)| *level)
    }

    pub fn may_take_ammo(self) -> bool {
        self > Self::None
    }

    pub fn is_admin(self) -> bool {
        self >= Self::Admin
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserAccess {
    pub username: String,
    pub level: AccessLevel,

    pub save: bool,
}

impl UserAccess {
    pub fn load(username: String, rank: i32) -> Self {
        Self {
            username,
            level: AccessLevel::from_ordinal(rank),
            save: true,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UserList {
    users: Vec<UserAccess>,
}

impl UserList {
    pub fn users(&self) -> &[UserAccess] {
        &self.users
    }

    pub fn level_of(&self, username: &str) -> AccessLevel {
        self.users
            .iter()
            .find(|u| u.username.eq_ignore_ascii_case(username))
            .map_or(AccessLevel::None, |u| u.level)
    }

    pub fn add(&mut self, username: &str, level: AccessLevel, save: bool) {
        self.remove(username);
        self.users.push(UserAccess {
            username: username.to_owned(),
            level,
            save,
        });
    }

    pub fn remove(&mut self, username: &str) -> bool {
        let before = self.users.len();
        self.users
            .retain(|u| !u.username.eq_ignore_ascii_case(username));
        self.users.len() != before
    }

    pub fn saved(&self) -> impl Iterator<Item = &UserAccess> {
        self.users.iter().filter(|u| u.save)
    }

    pub fn load(entries: impl IntoIterator<Item = UserAccess>) -> Self {
        Self {
            users: entries.into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_matches_name_or_display_name_ignoring_case() {
        assert_eq!(AccessLevel::get("admin"), AccessLevel::Admin);
        assert_eq!(AccessLevel::get("Standard"), AccessLevel::User);
        assert_eq!(AccessLevel::get("bogus"), AccessLevel::None);
    }

    #[test]
    fn rank_out_of_range_is_none() {
        assert_eq!(AccessLevel::from_ordinal(4), AccessLevel::Owner);
        assert_eq!(AccessLevel::from_ordinal(5), AccessLevel::None);
        assert_eq!(AccessLevel::from_ordinal(-1), AccessLevel::None);
    }

    #[test]
    fn add_replaces_and_lookup_ignores_case() {
        let mut list = UserList::default();
        list.add("Steve", AccessLevel::Admin, true);
        list.add("steve", AccessLevel::User, false);
        assert_eq!(list.users().len(), 1);
        assert_eq!(list.level_of("STEVE"), AccessLevel::User);
        assert_eq!(list.saved().count(), 0);
        assert!(list.remove("STEVE"));
        assert!(!list.remove("STEVE"));
    }
}
