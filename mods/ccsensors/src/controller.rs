//! The sensor controller's state: its card, channel and owner, its buttons, and how it is saved.
//!
//! The stack itself is the engine's; the hooks report every change with [`Controller::sync`].

use crate::cards::{card, encoded, Card, Kind, CONTROLLER_SLOT};
use crate::{owner_from, saved_channel, CHANNEL_KEY, NONE, OWNER_KEY};

/// Whether the item may go in `slot`: the one rule for the screen, pipes and hoppers.
pub fn accepts(slot: usize, item_id: &str) -> bool {
    slot == CONTROLLER_SLOT && transmitter(card(item_id)).is_some()
}

fn transmitter(card: Option<&Card>) -> Option<u8> {
    match card?.kind {
        Kind::Transmitter(channel) => Some(channel),
        Kind::Sensor(_) => None,
    }
}

/// The three buttons that share one place on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    New,
    Decode,
    Encode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controller {
    /// The channel of the card in the slot, 0 for a blank one.
    card: Option<u8>,
    channel: Option<u8>,
    owner: Option<String>,
    /// The original forgets the owning player, but not the name, when it is loaded.
    owner_known: bool,
}

impl Controller {
    /// The channel it belongs to; join it again after a load.
    pub fn channel(&self) -> Option<u8> {
        self.channel
    }

    pub fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    /// The value of the block's `channel` state.
    pub fn channel_state(&self) -> String {
        self.channel.unwrap_or(0).to_string()
    }

    /// Takes over what the slot holds now, however it got there. The channel stays.
    /// Call it after a load too: the card is not among the saved values.
    pub fn sync(&mut self, card: Option<&Card>) {
        self.card = transmitter(card);
    }

    /// An encoded card was put in by a click on the block: unlike one put in through the screen,
    /// it sets the channel.
    pub fn put_in_by_click(&mut self, card: &Card) {
        self.sync(Some(card));
        self.take_card_channel();
    }

    /// The channel button that shows, and the only one a press may be taken from.
    pub fn button(&self) -> Option<Button> {
        match (self.channel, self.card) {
            (Some(_), Some(0)) => Some(Button::Encode),
            (Some(_), _) => None,
            (None, Some(1..)) => Some(Button::Decode),
            (None, _) => Some(Button::New),
        }
    }

    /// New was pressed: takes `free`, the lowest free channel, `None` when the network is full.
    /// True when the channel changed.
    pub fn new_channel(&mut self, free: Option<u8>) -> bool {
        if self.button() != Some(Button::New) || free.is_none() {
            return false;
        }
        self.channel = free;
        true
    }

    /// Decode was pressed: takes the card's channel. True when the channel changed.
    pub fn decode(&mut self) -> bool {
        let live = self.button() == Some(Button::Decode);
        if live {
            self.take_card_channel();
        }
        live
    }

    fn take_card_channel(&mut self) {
        if let Some(1..) = self.card {
            self.channel = self.card;
        }
    }

    /// Encode was pressed: the card that replaces the one in the slot. It gets [`Self::owner`] as
    /// its own.
    pub fn encode(&mut self) -> Option<&'static Card> {
        if self.button() != Some(Button::Encode) {
            return None;
        }
        let card = encoded(self.channel?)?;
        self.sync(Some(card));
        Some(card)
    }

    /// The player who placed the block owns it.
    pub fn placed_by(&mut self, player: &str) {
        self.owner = owner_from(Some(player.to_owned()));
        self.owner_known = self.owner.is_some();
    }

    /// Whether the SetOwner button is live for `player`. After a load it is dead for everybody, as
    /// in the original. When it is pressed, the card in the slot gets [`Self::owner`] as its own.
    pub fn may_set_owner(&self, player: &str) -> bool {
        self.owner_known && self.owner() == Some(player)
    }

    /// Reads the saved values; a missing or broken one gets a new controller's.
    pub fn load(int: impl Fn(&str) -> Option<i32>, text: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            channel: saved_channel(int(CHANNEL_KEY)),
            owner: owner_from(text(OWNER_KEY)),
            ..Self::default()
        }
    }

    /// The whole numbers to save, by key.
    pub fn ints(&self) -> [(&'static str, i32); 1] {
        [(CHANNEL_KEY, self.channel.map_or(NONE, i32::from))]
    }

    /// The texts to save, by key. No owner is an empty text.
    pub fn texts(&self) -> [(&'static str, &str); 1] {
        [(OWNER_KEY, self.owner().unwrap_or_default())]
    }
}
