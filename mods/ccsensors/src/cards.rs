//! The 23 cards as data, and what a click with one on a block does.

/// What a card carries. 0 is the blank card of either kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A transmitter card and its channel, 1 to 10.
    Transmitter(u8),
    /// A sensor card and its module, 1 to 11.
    Sensor(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Card {
    /// The full item id.
    pub id: &'static str,
    pub kind: Kind,
}

impl Card {
    /// The value of the block's `channel` or `module` state while this card is in the slot.
    pub fn state(&self) -> String {
        let (Kind::Transmitter(number) | Kind::Sensor(number)) = self.kind;
        number.to_string()
    }
}

const fn transmitter(channel: u8, id: &'static str) -> Card {
    Card {
        id,
        kind: Kind::Transmitter(channel),
    }
}

const fn sensor(module: u8, id: &'static str) -> Card {
    Card {
        id,
        kind: Kind::Sensor(module),
    }
}

/// The one module card a click on a sensor puts in.
const PROXIMITY: u8 = 10;

pub static CARDS: [Card; 23] = [
    transmitter(0, "ccsensors:blank_transmitter_card"),
    transmitter(1, "ccsensors:red_transmitter_card"),
    transmitter(2, "ccsensors:purple_transmitter_card"),
    transmitter(3, "ccsensors:blue_transmitter_card"),
    transmitter(4, "ccsensors:cyan_transmitter_card"),
    transmitter(5, "ccsensors:green_transmitter_card"),
    transmitter(6, "ccsensors:yellow_transmitter_card"),
    transmitter(7, "ccsensors:white_transmitter_card"),
    transmitter(8, "ccsensors:orange_transmitter_card"),
    transmitter(9, "ccsensors:black_transmitter_card"),
    transmitter(10, "ccsensors:pink_transmitter_card"),
    sensor(0, "ccsensors:blank_sensor_card"),
    sensor(1, "ccsensors:world_sensor_card"),
    sensor(2, "ccsensors:inventory_sensor_card"),
    sensor(3, "ccsensors:buildcraft_sensor_card"),
    sensor(4, "ccsensors:industrialcraft_sensor_card"),
    sensor(5, "ccsensors:forestry_sensor_card"),
    sensor(6, "ccsensors:redpower_sensor_card"),
    sensor(7, "ccsensors:equivalent_exchange_sensor_card"),
    sensor(8, "ccsensors:aps_sensor_card"),
    sensor(9, "ccsensors:thaumcraft_sensor_card"),
    sensor(PROXIMITY, "ccsensors:proximity_sensor_card"),
    sensor(11, "ccsensors:magic_sensor_card"),
];

/// The card with this full item id; `None` for any other item.
pub fn card(id: &str) -> Option<&'static Card> {
    CARDS.iter().find(|card| card.id == id)
}

/// The transmitter card encoded with `channel`; `None` for channel 0 and for one without a card.
pub fn encoded(channel: u8) -> Option<&'static Card> {
    CARDS
        .iter()
        .find(|card| channel > 0 && card.kind == Kind::Transmitter(channel))
}

/// The remote sensor's slot for a module card.
pub const SENSOR_MODULE_SLOT: usize = 0;
/// The remote sensor's slot for a transmitter card.
pub const SENSOR_TRANSMITTER_SLOT: usize = 1;
/// The controller's only slot, for a transmitter card.
pub const CONTROLLER_SLOT: usize = 0;

/// The block that was clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Sensor {
        module_empty: bool,
        transmitter_empty: bool,
    },
    Controller {
        slot_empty: bool,
        /// The channel it has joined, if any.
        channel: Option<u8>,
    },
    /// Any block that is not this mod's.
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// One held card goes into `slot`, in creative too, and the block takes over what it carries.
    PutIn {
        slot: usize,
        chat: Option<String>,
    },
    /// The whole held stack becomes this card. The slot is left alone.
    Encode(&'static Card),
    /// The click is used up and nothing changes.
    Nothing,
    OpenScreen,
    /// Not ours: the clicked block's own use goes on.
    Pass,
}

/// What a right-click on a block does. `held` is `None` for an empty hand and for any other item.
///
/// Only for clicks on a block: a card used in the air does nothing.
pub fn click(held: Option<&Card>, clicked: Clicked) -> Outcome {
    match (held.map(|card| card.kind), clicked) {
        // The original stops these before any block is asked, chests and doors included (spec Q9).
        // shortcut: Magic is stopped on every block, the original lets it through on one without a
        // block entity; split it off if spec Q8 keeps the card.
        (Some(Kind::Sensor(module)), _) if module != PROXIMITY => Outcome::Nothing,
        (_, Clicked::Other) => Outcome::Pass,

        // The original refuses a blank card here, by a click and in the screen's slot alike.
        (
            Some(Kind::Transmitter(channel)),
            Clicked::Sensor {
                transmitter_empty, ..
            },
        ) if channel > 0 && transmitter_empty => Outcome::PutIn {
            slot: SENSOR_TRANSMITTER_SLOT,
            chat: Some(format!("Channel Frequency set to:{channel}.0")),
        },
        (Some(Kind::Sensor(_)), Clicked::Sensor { module_empty, .. }) if module_empty => {
            Outcome::PutIn {
                slot: SENSOR_MODULE_SLOT,
                // The raw item name is what the original prints.
                chat: Some("Sensor set to:item.ComputerSensorCard".to_owned()),
            }
        }
        (Some(_), Clicked::Sensor { .. }) => Outcome::Nothing,

        (Some(Kind::Transmitter(0)), Clicked::Controller { channel, .. }) => channel
            .and_then(encoded)
            .map_or(Outcome::Nothing, Outcome::Encode),
        (Some(Kind::Transmitter(_)), Clicked::Controller { slot_empty, .. }) => {
            if slot_empty {
                Outcome::PutIn {
                    slot: CONTROLLER_SLOT,
                    chat: None,
                }
            } else {
                Outcome::Nothing
            }
        }

        (_, Clicked::Sensor { .. } | Clicked::Controller { .. }) => Outcome::OpenScreen,
    }
}
