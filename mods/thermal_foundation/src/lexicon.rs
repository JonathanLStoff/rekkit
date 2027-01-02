use std::collections::BTreeMap;

pub const STACK_SIZE: u32 = 1;
pub const STAMP_WINDOW_TICKS: u64 = 20;
pub const SAFE_FOLDERS: [&str; 5] = ["storage_blocks", "ores", "dusts", "ingots", "nuggets"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Study,
    Transmute,
}

impl Screen {
    pub const fn for_empowered(empowered: bool) -> Self {
        if empowered {
            Screen::Transmute
        } else {
            Screen::Study
        }
    }
}

pub fn empower_sound(empowered: bool) -> (&'static str, f32, f32) {
    if empowered {
        ("minecraft:entity.lightning_bolt.thunder", 0.4, 1.0)
    } else {
        ("minecraft:entity.experience_orb.pickup", 0.2, 0.6)
    }
}

pub fn is_safe(tag: &str) -> bool {
    tag.strip_prefix("c:")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(folder, _)| SAFE_FOLDERS.contains(&folder))
}

pub fn is_excluded(tag: &str) -> bool {
    tag.starts_with("c:storage_blocks/") && (tag.contains("cloth") || tag.contains("glass"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListMode {
    Whitelist,
    Blacklist,
}

pub fn default_listed(tag: &str, mode: ListMode) -> bool {
    let wanted = is_safe(tag) && !is_excluded(tag);
    match mode {
        ListMode::Whitelist => wanted,
        ListMode::Blacklist => !wanted,
    }
}

pub fn can_cycle(len: usize) -> bool {
    len > 1
}

pub fn cycle(index: usize, len: usize, forward: bool) -> usize {
    if len == 0 {
        0
    } else if forward {
        (index % len + 1) % len
    } else {
        (index % len + len - 1) % len
    }
}

pub fn clamp_index(index: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        index % len
    }
}

pub fn resolve_stack<'a>(
    stored: Option<&'a str>,
    still_matches: bool,
    stacks: &[&'a str],
) -> Option<&'a str> {
    match stored {
        Some(stack) if still_matches => Some(stack),
        _ => stacks.first().copied(),
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Preferences {
    entries: BTreeMap<String, String>,
}

impl Preferences {
    pub fn set(&mut self, name: &str, stack: &str) {
        self.entries.insert(name.to_owned(), stack.to_owned());
    }

    pub fn clear(&mut self, name: &str) {
        self.entries.remove(name);
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
}

pub fn can_transmute(
    input: Option<&str>,
    target: Option<&str>,
    shares_name: bool,
    output: Option<(&str, u32)>,
    max_stack: u32,
) -> bool {
    let (Some(input), Some(target)) = (input, target) else {
        return false;
    };
    if input == target || !shares_name {
        return false;
    }
    match output {
        None => true,
        Some((item, count)) => item == target && count < max_stack,
    }
}

pub fn transmute_counts(input: u32, output: u32, max_stack: u32) -> (u32, u32) {
    let moved = input.min(max_stack.saturating_sub(output));
    (input - moved, output + moved)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseSlot {
    Input,
    Output,
}

pub const CLOSE_ORDER: [CloseSlot; 2] = [CloseSlot::Input, CloseSlot::Output];

pub fn pickup_converts(valid: bool, now: u64, stamp: u64) -> bool {
    valid && now.saturating_sub(stamp) <= STAMP_WINDOW_TICKS
}
