use crate::cards::{card, encoded, Card, Kind, CONTROLLER_SLOT};
use crate::{owner_from, saved_channel, CHANNEL_KEY, NONE, OWNER_KEY};

pub fn accepts(slot: usize, item_id: &str) -> bool {
    slot == CONTROLLER_SLOT && transmitter(card(item_id)).is_some()
}

fn transmitter(card: Option<&Card>) -> Option<u8> {
    match card?.kind {
        Kind::Transmitter(channel) => Some(channel),
        Kind::Sensor(_) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    New,
    Decode,
    Encode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controller {
    card: Option<u8>,
    channel: Option<u8>,
    owner: Option<String>,

    owner_known: bool,
}

impl Controller {
    pub fn channel(&self) -> Option<u8> {
        self.channel
    }

    pub fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    pub fn channel_state(&self) -> String {
        self.channel.unwrap_or(0).to_string()
    }

    pub fn sync(&mut self, card: Option<&Card>) {
        self.card = transmitter(card);
    }

    pub fn put_in_by_click(&mut self, card: &Card) {
        self.sync(Some(card));
        self.take_card_channel();
    }

    pub fn button(&self) -> Option<Button> {
        match (self.channel, self.card) {
            (Some(_), Some(0)) => Some(Button::Encode),
            (Some(_), _) => None,
            (None, Some(1..)) => Some(Button::Decode),
            (None, _) => Some(Button::New),
        }
    }

    pub fn new_channel(&mut self, free: Option<u8>) -> bool {
        if self.button() != Some(Button::New) || free.is_none() {
            return false;
        }
        self.channel = free;
        true
    }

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

    pub fn encode(&mut self) -> Option<&'static Card> {
        if self.button() != Some(Button::Encode) {
            return None;
        }
        let card = encoded(self.channel?)?;
        self.sync(Some(card));
        Some(card)
    }

    pub fn placed_by(&mut self, player: &str) {
        self.owner = owner_from(Some(player.to_owned()));
        self.owner_known = self.owner.is_some();
    }

    pub fn may_set_owner(&self, player: &str) -> bool {
        self.owner_known && self.owner() == Some(player)
    }

    pub fn load(int: impl Fn(&str) -> Option<i32>, text: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            channel: saved_channel(int(CHANNEL_KEY)),
            owner: owner_from(text(OWNER_KEY)),
            ..Self::default()
        }
    }

    pub fn ints(&self) -> [(&'static str, i32); 1] {
        [(CHANNEL_KEY, self.channel.map_or(NONE, i32::from))]
    }

    pub fn texts(&self) -> [(&'static str, &str); 1] {
        [(OWNER_KEY, self.owner().unwrap_or_default())]
    }
}
