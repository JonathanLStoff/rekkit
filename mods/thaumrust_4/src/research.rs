use crate::aspect::{self, AspectList, ASPECTS};
use crate::save::Knowledge;
use crate::trees::Dice;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flags {
    pub special: bool,
    pub secondary: bool,
    pub round: bool,
    pub stub: bool,
    #[serde(rename = "virtual")]
    pub virtual_entry: bool,
    pub concealed: bool,
    pub hidden: bool,
    pub lost: bool,
    pub auto_unlock: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Triggers {
    pub items: Vec<String>,
    pub entities: Vec<String>,
    pub aspects: Vec<String>,
}

impl Triggers {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.entities.is_empty() && self.aspects.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Page {
    Text { text: String },
    Recipe { recipe: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub key: String,
    pub category: String,
    pub column: i32,
    pub row: i32,
    pub complexity: u8,
    pub icon: String,
    pub tags: BTreeMap<String, i32>,
    pub parents: Vec<String>,
    pub hidden_parents: Vec<String>,
    pub siblings: Vec<String>,
    pub flags: Flags,
    pub warp: i32,
    pub triggers: Triggers,
    pub pages: Vec<Page>,
}

impl Entry {
    pub fn tag_list(&self) -> AspectList {
        let mut list = AspectList::new();
        for (tag, amount) in &self.tags {
            list.add(tag, *amount);
        }
        list
    }
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    entries: Vec<Entry>,
}

fn triggered(e: &Entry, item: Option<&str>, entity: Option<&str>, aspects: &AspectList) -> bool {
    let t = &e.triggers;
    item.is_some_and(|i| t.items.iter().any(|x| x == i))
        || entity.is_some_and(|n| t.entities.iter().any(|x| x == n))
        || t.aspects.iter().any(|a| aspects.amount(a) > 0)
}

fn parts_known(tag: &str, discovered: &BTreeSet<String>) -> bool {
    match aspect::find(tag).and_then(|a| a.parts) {
        Some((p, q)) => discovered.contains(p) && discovered.contains(q),
        None => true,
    }
}

pub fn scan_valid(components: &AspectList, discovered: &BTreeSet<String>) -> bool {
    !components.is_empty() && components.iter().all(|(t, _)| parts_known(t, discovered))
}

pub fn sync_aspect(know: &mut Knowledge, tag: &str, amount: i32, cap: i32) {
    if know.discovered.insert(tag.to_owned()) {
        *know.pools.entry(tag.to_owned()).or_insert(0) += 2;
    }
    let pool = know.pools.get(tag).copied().unwrap_or(0);
    let mut amt = amount;
    if pool >= cap {
        amt = f64::from(amt).sqrt().floor() as i32;
    }
    if pool >= cap * 5 / 4 && amt > 1 {
        amt = 1;
    }
    *know.pools.entry(tag.to_owned()).or_insert(0) += amt;
}

pub fn scan(
    know: &mut Knowledge,
    key: &str,
    components: &AspectList,
    thaumometer: bool,
    cap: i32,
) -> bool {
    if !scan_valid(components, &know.discovered) {
        return false;
    }
    let mark = if thaumometer { '#' } else { '@' };
    if !know.scans.insert(format!("{mark}{key}")) {
        return true;
    }
    for (tag, amount) in components.iter() {
        let amt = if thaumometer { 1 } else { amount };
        sync_aspect(know, tag, amt, cap);
    }
    true
}

pub fn first_join(know: &mut Knowledge, dice: &mut dyn Dice) {
    if !know.pools.is_empty() {
        return;
    }
    for a in ASPECTS.iter().filter(|a| a.parts.is_none()) {
        know.pools
            .insert(a.tag.to_owned(), 15 + dice.below(5) as i32);
    }
}

impl Book {
    pub fn parse(text: &str) -> serde_json::Result<Book> {
        Ok(Book {
            entries: serde_json::from_str(text)?,
        })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.key == key)
    }

    fn parents_known(e: &Entry, know: &Knowledge) -> bool {
        e.parents
            .iter()
            .chain(&e.hidden_parents)
            .all(|p| know.research.contains(p))
    }

    pub fn can_unlock(&self, key: &str, know: &Knowledge) -> bool {
        match self.get(key) {
            Some(e) => {
                !know.research.contains(key)
                    && !e.flags.virtual_entry
                    && Self::parents_known(e, know)
            }
            None => false,
        }
    }

    fn grant(&self, key: &str, know: &mut Knowledge) {
        know.research.remove(&format!("@{key}"));
        know.research.insert(key.to_owned());
    }

    pub fn complete(&self, key: &str, know: &mut Knowledge) -> bool {
        if !self.can_unlock(key, know) {
            return false;
        }
        self.grant(key, know);
        if let Some(e) = self.get(key) {
            for sibling in &e.siblings {
                if self.can_unlock(sibling, know) {
                    self.grant(sibling, know);
                }
            }
        }
        true
    }

    pub fn clue(
        &self,
        know: &mut Knowledge,
        item: Option<&str>,
        entity: Option<&str>,
        aspects: &AspectList,
        dice: &mut dyn Dice,
    ) -> Option<String> {
        let found: Vec<&str> = self
            .entries
            .iter()
            .filter(|e| (e.flags.hidden || e.flags.lost) && triggered(e, item, entity, aspects))
            .filter(|e| {
                !know.research.contains(&e.key) && !know.research.contains(&format!("@{}", e.key))
            })
            .map(|e| e.key.as_str())
            .collect();
        if found.is_empty() {
            return None;
        }
        let key = found[dice.below(found.len() as u32) as usize].to_owned();
        know.research.insert(format!("@{key}"));
        Some(key)
    }

    pub fn random_hidden(&self, know: &Knowledge, dice: &mut dyn Dice) -> Option<&Entry> {
        let found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                e.flags.hidden
                    && !e.triggers.is_empty()
                    && !know.research.contains(&e.key)
                    && Self::parents_known(e, know)
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        Some(found[dice.below(found.len() as u32) as usize])
    }
}
