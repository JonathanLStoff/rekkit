//! Items as a network knows them.

use serde::{Deserialize, Serialize};

/// A kind of item: another damage or other data is another kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    #[serde(default)]
    pub damage: i32,
    /// Its other components, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    #[serde(flatten)]
    pub item: Item,
    pub count: i64,
}

impl Item {
    pub fn plain(id: &str) -> Self {
        Self {
            id: id.into(),
            damage: 0,
            extra: None,
        }
    }

    pub fn many(&self, count: i64) -> Stack {
        Stack {
            item: self.clone(),
            count,
        }
    }
}

/// Adds a stack to a list that has each item once.
pub fn add(list: &mut Vec<Stack>, stack: &Stack) {
    match list.iter_mut().find(|s| s.item == stack.item) {
        Some(same) => same.count += stack.count,
        None => list.push(stack.clone()),
    }
}
