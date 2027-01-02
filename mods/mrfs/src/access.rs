#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Right {
    Ffb,
    Eb,
    Csr,
    Sr,
    Oss,
    Rpb,
    Aai,
    Ucs,
}

impl Right {
    pub const ALL: [Right; 8] = [
        Right::Ffb,
        Right::Eb,
        Right::Csr,
        Right::Sr,
        Right::Oss,
        Right::Rpb,
        Right::Aai,
        Right::Ucs,
    ];

    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rights(u8);

impl Rights {
    pub fn with(mut self, right: Right) -> Self {
        self.grant(right);
        self
    }

    pub fn grant(&mut self, right: Right) {
        self.0 |= right.bit();
    }

    pub fn revoke(&mut self, right: Right) {
        self.0 &= !right.bit();
    }

    pub fn contains(self, right: Right) -> bool {
        self.0 & right.bit() != 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub uuid: u128,
    pub name: String,
    pub rights: Rights,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card {
    Blank,
    PersonalId {
        owner: u128,
        name: String,
        rights: Rights,
    },
    Access {
        link_id: u64,
        validity: u32,
        rights: Rights,
    },
    SecurityLink {
        station_id: u64,
    },
}

impl Card {
    fn id_grants(&self, uuid: u128, right: Right) -> bool {
        match self {
            Card::PersonalId { owner, rights, .. } => *owner == uuid && rights.contains(right),
            _ => false,
        }
    }

    fn access_grants(&self, station_id: u64, right: Right) -> bool {
        match self {
            Card::Access {
                link_id,
                validity,
                rights,
            } => *link_id == station_id && *validity > 0 && rights.contains(right),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub uuid: u128,
    pub name: String,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityStation {
    pub id: u64,
    pub active: bool,
    pub owner: Option<Member>,
    pub members: Vec<Member>,
    pub admins: Vec<u128>,
    pub admin_names: Vec<String>,
    pub cards: Vec<Card>,
}

impl SecurityStation {
    pub fn grants(&self, player: &Player, right: Right) -> bool {
        if !self.active {
            return true;
        }
        if self.admins.contains(&player.uuid) {
            return true;
        }
        if !player.name.is_empty()
            && self
                .admin_names
                .iter()
                .any(|admin| admin.eq_ignore_ascii_case(&player.name))
        {
            return true;
        }
        if self.owner.as_ref().is_some_and(|o| o.uuid == player.uuid) {
            return true;
        }
        if self
            .members
            .iter()
            .any(|m| m.uuid == player.uuid && m.rights.contains(right))
        {
            return true;
        }
        if self
            .cards
            .iter()
            .any(|card| card.id_grants(player.uuid, right))
        {
            return true;
        }
        player
            .cards
            .iter()
            .any(|card| card.access_grants(self.id, right))
    }
}

pub fn allowed(
    station: Option<&SecurityStation>,
    player: &Player,
    right: Right,
    unlinked_grant: bool,
) -> bool {
    match station {
        None => unlinked_grant,
        Some(station) => station.grants(player, right),
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccessType {
    #[default]
    Admin,
    Everyone,
    Capacitor,
    Projector,
}

impl AccessType {
    pub fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Everyone,
            2 => Self::Capacitor,
            3 => Self::Projector,
            _ => Self::Admin,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn next(self) -> Self {
        Self::from_index((self.index() + 1) % 4)
    }
}
