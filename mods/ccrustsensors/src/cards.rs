#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transmitter(u8),

    Sensor(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Card {
    pub id: &'static str,
    pub kind: Kind,
}

impl Card {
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

const PROXIMITY: u8 = 10;

pub const MAGIC: u8 = 11;

pub static CARDS: [Card; 23] = [
    transmitter(0, "ccrustsensors:blank_transmitter_card"),
    transmitter(1, "ccrustsensors:red_transmitter_card"),
    transmitter(2, "ccrustsensors:purple_transmitter_card"),
    transmitter(3, "ccrustsensors:blue_transmitter_card"),
    transmitter(4, "ccrustsensors:cyan_transmitter_card"),
    transmitter(5, "ccrustsensors:green_transmitter_card"),
    transmitter(6, "ccrustsensors:yellow_transmitter_card"),
    transmitter(7, "ccrustsensors:white_transmitter_card"),
    transmitter(8, "ccrustsensors:orange_transmitter_card"),
    transmitter(9, "ccrustsensors:black_transmitter_card"),
    transmitter(10, "ccrustsensors:pink_transmitter_card"),
    sensor(0, "ccrustsensors:blank_sensor_card"),
    sensor(1, "ccrustsensors:world_sensor_card"),
    sensor(2, "ccrustsensors:inventory_sensor_card"),
    sensor(3, "ccrustsensors:buildcraft_sensor_card"),
    sensor(4, "ccrustsensors:industrialcraft_sensor_card"),
    sensor(5, "ccrustsensors:forestry_sensor_card"),
    sensor(6, "ccrustsensors:redpower_sensor_card"),
    sensor(7, "ccrustsensors:equivalent_exchange_sensor_card"),
    sensor(8, "ccrustsensors:aps_sensor_card"),
    sensor(9, "ccrustsensors:thaumcraft_sensor_card"),
    sensor(PROXIMITY, "ccrustsensors:proximity_sensor_card"),
    sensor(MAGIC, "ccrustsensors:magic_sensor_card"),
];

pub fn card(id: &str) -> Option<&'static Card> {
    CARDS.iter().find(|card| card.id == id)
}

pub fn encoded(channel: u8) -> Option<&'static Card> {
    CARDS
        .iter()
        .find(|card| channel > 0 && card.kind == Kind::Transmitter(channel))
}

pub const SENSOR_MODULE_SLOT: usize = 0;

pub const SENSOR_TRANSMITTER_SLOT: usize = 1;

pub const CONTROLLER_SLOT: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Sensor {
        module_empty: bool,
        transmitter_empty: bool,
    },
    Controller {
        slot_empty: bool,

        channel: Option<u8>,
    },

    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    PutIn { slot: usize, chat: Option<String> },

    Encode(&'static Card),

    Nothing,
    OpenScreen,

    Pass,
}

pub fn click(held: Option<&Card>, clicked: Clicked) -> Outcome {
    match (held.map(|card| card.kind), clicked) {
        (Some(Kind::Sensor(module)), _) if module != PROXIMITY => Outcome::Nothing,
        (_, Clicked::Other) => Outcome::Pass,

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
