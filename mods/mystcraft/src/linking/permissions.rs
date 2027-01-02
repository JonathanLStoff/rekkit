use super::options::LinkOptions;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lists {
    pub permit_entry: BTreeSet<String>,
    pub restrict_entry: BTreeSet<String>,
    pub permit_depart: BTreeSet<String>,
    pub restrict_depart: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Player,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Traveller {
    pub kind: Kind,
    pub alive: bool,
    pub riding: bool,
    pub op: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Dead,
    Riding,
    SameDimension,
    Disarmed,
    Depart,
    Entry,
}

pub fn check(who: Traveller, from: &str, link: &LinkOptions, lists: &Lists) -> Result<(), Refusal> {
    if who.op {
        return Ok(());
    }
    if !who.alive {
        return Err(Refusal::Dead);
    }
    if who.riding {
        return Err(Refusal::Riding);
    }
    if from == link.dimension && !link.intra_linking {
        return Err(Refusal::SameDimension);
    }
    if who.kind == Kind::Other {
        return if link.disarm {
            Err(Refusal::Disarmed)
        } else {
            Ok(())
        };
    }
    let leaves_blocked = lists.restrict_depart.contains(from)
        || (!lists.permit_depart.is_empty() && !lists.permit_depart.contains(from));
    if leaves_blocked {
        return Err(Refusal::Depart);
    }
    let enters_blocked = lists.restrict_entry.contains(&link.dimension)
        || (!lists.permit_entry.is_empty() && !lists.permit_entry.contains(&link.dimension));
    if enters_blocked {
        return Err(Refusal::Entry);
    }
    Ok(())
}
