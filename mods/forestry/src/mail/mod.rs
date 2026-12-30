//! Mail: letters, stamps and delivery rules.

use rekkit_core::inventory::ItemStack;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ATTACHMENTS: usize = 18;
pub const LETTER_SLOTS: usize = 22;
pub const BOX_SLOTS: usize = 84;
pub const STATION_SLOTS: usize = 40;
pub const TEXT_MAX: usize = 128;
pub const STAMPS: [u32; 7] = [1, 2, 5, 10, 20, 50, 100];
const GOOD: usize = 0;
const OFFER: std::ops::Range<usize> = 1..5;
const PAPER: std::ops::Range<usize> = 5..11;
const STAMP: std::ops::Range<usize> = 11..15;
const RECEIVE: std::ops::Range<usize> = 15..30;
const SEND: std::ops::Range<usize> = 30..40;

pub fn stamp_value(id: &str) -> Option<u32> {
    let value = id
        .strip_prefix("forestry:stamps_")?
        .strip_suffix('n')?
        .parse()
        .ok()?;
    STAMPS.contains(&value).then_some(value)
}

fn stamp(value: u32, count: u32) -> ItemStack {
    ItemStack::new(format!("forestry:stamps_{value}n"), count)
}

pub fn alike(a: &ItemStack, b: &ItemStack) -> bool {
    a.item_id == b.item_id && a.damage == b.damage && a.extra == b.extra
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    AlreadyMailed,
    NotPostpaid,
    NotMailable,
    NoMailbox,
    MailboxFull,
    ResponseNotMailable,
    InsufficientOffer,
    InsufficientTradeGood,
    InsufficientBuffer,
    InsufficientPaper,
    InsufficientStamps,
}

impl Refusal {
    pub fn message(self) -> &'static str {
        match self {
            Self::AlreadyMailed => "This letter has already been mailed.",
            Self::NotPostpaid => "The letter is not postpaid.",
            Self::NotMailable => "That cannot be mailed: a letter needs a recipient.",
            Self::NoMailbox => "There is no mailbox for that recipient.",
            Self::MailboxFull => "The recipient's mailbox is full.",
            Self::ResponseNotMailable => "The trade station could not mail its answer.",
            Self::InsufficientOffer => "Your offer does not match the trade station's price.",
            Self::InsufficientTradeGood => "The trade station is out of goods.",
            Self::InsufficientBuffer => "The trade station has no room for your payment.",
            Self::InsufficientPaper => "The trade station is out of paper.",
            Self::InsufficientStamps => "The trade station is out of stamps.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Address {
    pub trader: bool,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum State {
    #[default]
    Fresh,
    Stamped,
    Opened,
    Emptied,
}

impl State {
    pub fn id(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Stamped => "stamped",
            Self::Opened => "opened",
            Self::Emptied => "emptied",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub processed: bool,
    pub state: State,
    pub sender: Option<Address>,
    pub recipient: Option<Address>,
    pub text: String,
    /// 0..18 attachments, 18..22 postage.
    pub slots: Vec<Option<ItemStack>>,
}

impl Default for Letter {
    fn default() -> Self {
        Self {
            processed: false,
            state: State::Fresh,
            sender: None,
            recipient: None,
            text: String::new(),
            slots: vec![None; LETTER_SLOTS],
        }
    }
}

impl Letter {
    pub fn attached(&self) -> u32 {
        self.slots[..ATTACHMENTS].iter().flatten().count() as u32
    }

    pub fn required_postage(&self) -> u32 {
        1 + self.attached()
    }

    pub fn postage(&self) -> u32 {
        let stamps = self.slots[ATTACHMENTS..].iter().flatten();
        stamps
            .map(|s| stamp_value(&s.item_id).unwrap_or(0) * s.count)
            .sum()
    }

    pub fn is_post_paid(&self) -> bool {
        self.postage() >= self.required_postage()
    }

    pub fn is_mailable(&self) -> bool {
        !self.processed && self.recipient.as_ref().is_some_and(|r| !r.name.is_empty())
    }

    /// "", "small" or "big".
    pub fn size(&self) -> &'static str {
        match self.attached() {
            0 | 1 => "",
            2..=5 => "small",
            _ => "big",
        }
    }

    /// `closeLetter`'s state change.
    pub fn settle(&mut self) {
        self.state = match self.state {
            State::Opened if self.attached() == 0 => State::Emptied,
            State::Fresh | State::Stamped if self.is_mailable() && self.is_post_paid() => {
                State::Stamped
            }
            State::Fresh | State::Stamped => State::Fresh,
            state => state,
        };
    }

    pub fn open(&mut self) {
        if self.processed && matches!(self.state, State::Fresh | State::Stamped) {
            self.state = State::Opened;
        }
    }

    pub fn accepts(&self, slot: usize, item: &str) -> bool {
        if self.processed {
            false
        } else if slot >= ATTACHMENTS {
            stamp_value(item).is_some()
        } else {
            !matches!(item, "forestry:letters" | "forestry:catalogue")
        }
    }
}

/// Adds all of `stack` to `slots`, or changes nothing.
fn insert(slots: &mut [Option<ItemStack>], stack: &ItemStack) -> bool {
    let mut next = slots.to_vec();
    let mut left = stack.count;
    for held in next.iter_mut().flatten().filter(|h| alike(h, stack)) {
        let put = left.min(held.max_stack_size.saturating_sub(held.count));
        held.count += put;
        left -= put;
    }
    for slot in next.iter_mut().filter(|s| s.is_none()) {
        if left == 0 {
            break;
        }
        let put = left.min(stack.max_stack_size.max(1));
        *slot = Some(ItemStack {
            count: put,
            ..stack.clone()
        });
        left -= put;
    }
    if left == 0 {
        slots.clone_from_slice(&next);
    }
    left == 0
}

fn remove(slots: &mut [Option<ItemStack>], mut count: u32, like: impl Fn(&ItemStack) -> bool) {
    for slot in slots {
        if let Some(held) = slot.as_mut().filter(|h| like(h)) {
            let take = count.min(held.count);
            held.count -= take;
            count -= take;
            if held.count == 0 {
                *slot = None;
            }
        }
    }
}

fn count(slots: &[Option<ItemStack>], like: impl Fn(&ItemStack) -> bool) -> u32 {
    slots
        .iter()
        .flatten()
        .filter(|h| like(h))
        .map(|h| h.count)
        .sum()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Station {
    pub owner: String,
    /// Dimension and block of the station.
    pub at: (String, [i32; 3]),
    pub slots: Vec<Option<ItemStack>>,
    /// `VRT`: trades without paper, stock or stamps of its own.
    #[serde(default)]
    pub virtualised: bool,
}

/// What a pipe moved into or out of a station's slot.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Move {
    pub slot: usize,
    pub stack: ItemStack,
    pub out: bool,
}

impl Station {
    pub fn new(owner: String, at: (String, [i32; 3])) -> Self {
        Self {
            owner,
            at,
            slots: vec![None; STATION_SLOTS],
            virtualised: false,
        }
    }

    pub fn accepts(slot: usize, item: &str) -> bool {
        if PAPER.contains(&slot) {
            item == "minecraft:paper"
        } else if STAMP.contains(&slot) {
            stamp_value(item).is_some()
        } else {
            !RECEIVE.contains(&slot) && item != "forestry:letters"
        }
    }

    /// `canSlotAccept`: paper, stamps and the trade good's stock go in from a side.
    pub fn pipe_takes(&self, slot: usize, stack: &ItemStack) -> bool {
        if SEND.contains(&slot) {
            self.good().is_some_and(|good| alike(good, stack))
        } else {
            (PAPER.contains(&slot) || STAMP.contains(&slot)) && Self::accepts(slot, &stack.item_id)
        }
    }

    /// Only the received payment comes out of a side.
    pub fn pipe_gives(slot: usize) -> bool {
        RECEIVE.contains(&slot)
    }

    pub fn moved(&mut self, moves: &[Move]) {
        for Move { slot, stack, out } in moves {
            let Some(held) = self.slots.get_mut(*slot) else {
                continue;
            };
            match held {
                Some(there) if *out => {
                    there.count = there.count.saturating_sub(stack.count);
                    if there.count == 0 {
                        *held = None;
                    }
                }
                Some(there) => there.count += stack.count,
                None if !*out => *held = Some(stack.clone()),
                None => {}
            }
        }
    }

    /// The price, alike stacks summed.
    pub fn offer(&self) -> Vec<ItemStack> {
        condensed(&self.slots[OFFER])
    }

    pub fn good(&self) -> Option<&ItemStack> {
        self.slots[GOOD].as_ref()
    }

    fn stock_orders(&self) -> u32 {
        self.good()
            .map_or(0, |g| count(&self.slots[SEND], |h| alike(h, g)) / g.count)
    }

    fn papers(&self) -> u32 {
        count(&self.slots[PAPER], |h| h.item_id == "minecraft:paper")
    }

    /// The stamps (value, count) that make up `due`, largest first.
    fn stamps_for(&self, due: u32) -> Option<Vec<(u32, u32)>> {
        let mut left = due;
        let mut used = Vec::new();
        for value in STAMPS.iter().rev().copied() {
            let have = if self.virtualised {
                99
            } else {
                count(&self.slots[STAMP], |h| {
                    stamp_value(&h.item_id) == Some(value)
                })
            };
            let n = have.min(left / value);
            if n > 0 {
                used.push((value, n));
                left -= n * value;
            }
        }
        (left == 0).then_some(used)
    }

    fn postage(&self) -> u32 {
        let held = self.slots[STAMP].iter().flatten();
        held.filter_map(|h| Some(stamp_value(&h.item_id)? * h.count))
            .sum()
    }

    fn pay(&mut self, stamps: &[(u32, u32)], paper: u32) {
        for &(value, n) in stamps {
            remove(&mut self.slots[STAMP], n, |h| {
                stamp_value(&h.item_id) == Some(value)
            });
        }
        remove(&mut self.slots[PAPER], paper, |h| {
            h.item_id == "minecraft:paper"
        });
    }

    /// What keeps the station from trading, for its screen.
    pub fn trouble(&self) -> Option<&'static str> {
        if self.good().is_none() || self.offer().is_empty() {
            Some("No trade set")
        } else if self.virtualised {
            None
        } else if self.papers() < 2 {
            Some("No paper")
        } else if self.stamps_for(3).is_none() {
            Some("No stamps")
        } else if self.stock_orders() == 0 {
            Some("No supplies")
        } else {
            None
        }
    }
}

fn condensed(slots: &[Option<ItemStack>]) -> Vec<ItemStack> {
    let mut out: Vec<ItemStack> = Vec::new();
    for stack in slots.iter().flatten() {
        match out.iter_mut().find(|o| alike(o, stack)) {
            Some(found) => found.count += stack.count,
            None => out.push(stack.clone()),
        }
    }
    out
}

/// What the post office keeps with the save.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PostOffice {
    /// Stamps collected, by the index of `STAMPS`.
    pub collected: [u32; 7],
    /// PO boxes by lower-case player name.
    pub boxes: BTreeMap<String, Vec<Option<Letter>>>,
    pub stations: BTreeMap<String, Station>,
}

impl PostOffice {
    pub fn open_box(&mut self, player: &str) -> &mut Vec<Option<Letter>> {
        let held = self.boxes.entry(player.to_lowercase()).or_default();
        held.resize(BOX_SLOTS, None);
        held
    }

    pub fn register_station(&mut self, name: &str, station: Station) -> Result<(), &'static str> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            Err("Only letters and digits are allowed.")
        } else if self.stations.contains_key(name) {
            Err("That name is already taken.")
        } else {
            self.stations.insert(name.into(), station);
            Ok(())
        }
    }

    pub fn station_at(&self, at: &(String, [i32; 3])) -> Option<&str> {
        self.stations
            .iter()
            .find(|(_, s)| s.at == *at)
            .map(|(n, _)| n.as_str())
    }

    /// Delivers `letter` and collects its stamps; a refusal changes nothing.
    pub fn lodge(&mut self, letter: &Letter) -> Result<(), Refusal> {
        if letter.processed {
            return Err(Refusal::AlreadyMailed);
        }
        if !letter.is_post_paid() {
            return Err(Refusal::NotPostpaid);
        }
        let Some(to) = letter.recipient.as_ref().filter(|_| letter.is_mailable()) else {
            return Err(Refusal::NotMailable);
        };
        let mut next = self.clone();
        if to.trader {
            next.trade(&to.name, letter)?;
        } else {
            let held = next
                .boxes
                .get_mut(&to.name.to_lowercase())
                .ok_or(Refusal::NoMailbox)?;
            held.resize(BOX_SLOTS, None);
            let free = held
                .iter_mut()
                .find(|s| s.is_none())
                .ok_or(Refusal::MailboxFull)?;
            let mut copy = letter.clone();
            copy.processed = true;
            copy.slots[ATTACHMENTS..].fill(None);
            *free = Some(copy);
        }
        for stack in letter.slots[ATTACHMENTS..].iter().flatten() {
            let value = stamp_value(&stack.item_id);
            if let Some(tier) = STAMPS.iter().position(|v| Some(*v) == value) {
                next.collected[tier] += stack.count;
            }
        }
        *self = next;
        Ok(())
    }

    /// `TradeStation.handleLetter`; `lodge` drops every change on an error.
    fn trade(&mut self, name: &str, letter: &Letter) -> Result<(), Refusal> {
        let mut station = self.stations.get(name).ok_or(Refusal::NoMailbox)?.clone();
        let free = station.virtualised;
        // One sheet for the answer, one for the owner's notice.
        if !free && station.papers() < 2 {
            return Err(Refusal::InsufficientPaper);
        }
        let price = station.offer();
        let sent = condensed(&letter.slots[..ATTACHMENTS]);
        let got = |p: &ItemStack| {
            sent.iter()
                .filter(|s| alike(s, p))
                .map(|s| s.count)
                .sum::<u32>()
        };
        let paid = price.iter().map(|p| got(p) / p.count).min().unwrap_or(0);
        let good = station
            .good()
            .cloned()
            .filter(|_| paid > 0)
            .ok_or(Refusal::InsufficientOffer)?;
        let stocked = if free {
            paid
        } else {
            paid.min(station.stock_orders())
        };
        if stocked == 0 {
            return Err(Refusal::InsufficientTradeGood);
        }
        let mut orders = 0;
        let mut buffer = station.slots[RECEIVE].to_vec();
        while orders < stocked.min(ATTACHMENTS as u32) {
            if price.iter().all(|p| insert(&mut buffer, p)) {
                station.slots[RECEIVE].clone_from_slice(&buffer);
            } else if !free {
                break;
            }
            orders += 1;
        }
        if orders == 0 {
            return Err(Refusal::InsufficientBuffer);
        }
        let mut surplus: Vec<Option<ItemStack>> = letter.slots[..ATTACHMENTS].to_vec();
        for p in &price {
            remove(&mut surplus, p.count * orders, |h| alike(h, p));
        }
        let from = Address {
            trader: true,
            name: name.into(),
        };
        let mut reply = Letter {
            state: State::Stamped,
            sender: Some(from.clone()),
            recipient: letter.sender.clone(),
            text: "Your order is attached.".into(),
            ..Letter::default()
        };
        let goods = (0..orders).map(|_| good.clone());
        let back = goods.chain(surplus.into_iter().flatten()).take(ATTACHMENTS);
        for (slot, stack) in reply.slots.iter_mut().zip(back) {
            *slot = Some(stack);
        }
        let due = reply.required_postage();
        // The notice's one stamp has to be there too.
        if !free && station.postage() <= due {
            return Err(Refusal::InsufficientStamps);
        }
        let stamps = station.stamps_for(due).ok_or(Refusal::InsufficientStamps)?;
        for (slot, &(value, n)) in reply.slots[ATTACHMENTS..].iter_mut().zip(&stamps) {
            *slot = Some(stamp(value, n));
        }
        self.lodge(&reply)
            .map_err(|_| Refusal::ResponseNotMailable)?;
        remove(&mut station.slots[SEND], good.count * orders, |h| {
            alike(h, &good)
        });
        station.pay(&stamps, 1);
        // The owner's notice is paid for only when it arrives.
        if (free || station.papers() > 0) && station.stamps_for(1).is_some() {
            let buyer = letter
                .sender
                .as_ref()
                .map_or("someone", |s| s.name.as_str());
            let mut notice = Letter {
                state: State::Stamped,
                sender: Some(from),
                recipient: Some(Address {
                    trader: false,
                    name: station.owner.clone(),
                }),
                text: format!("{orders} order(s) filled for {buyer}."),
                ..Letter::default()
            };
            notice.slots[ATTACHMENTS] = Some(stamp(1, 1));
            if self.lodge(&notice).is_ok() {
                station.pay(&[(1, 1)], 1);
            }
        }
        self.stations.insert(name.into(), station);
        Ok(())
    }

    /// One collected stamp (its value), of `filter`'s tier if given.
    pub fn take_stamp(&mut self, filter: Option<u32>) -> Option<u32> {
        let tier = (0..STAMPS.len())
            .find(|&i| self.collected[i] > 0 && filter.is_none_or(|v| v == STAMPS[i]))?;
        self.collected[tier] -= 1;
        Some(STAMPS[tier])
    }
}
