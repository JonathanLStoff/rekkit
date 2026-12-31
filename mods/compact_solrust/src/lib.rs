pub mod hat;
pub mod sun;

pub const ID: &str = "compact_solrust";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voltage {
    Low,
    Medium,
    High,
}

impl Voltage {
    pub fn packet(self) -> u32 {
        match self {
            Voltage::Low => 8,
            Voltage::Medium => 64,
            Voltage::High => 512,
        }
    }

    pub fn tier(self) -> u8 {
        match self {
            Voltage::Low => 1,
            Voltage::Medium => 2,
            Voltage::High => 3,
        }
    }
}

pub fn makes_packet(scale_factor: u32, roll: f64) -> bool {
    scale_factor <= 1 || roll < 1.0 / f64::from(scale_factor)
}

pub const ARRAYS: [(&str, Voltage); 3] = [
    ("low_voltage_solar_array", Voltage::Low),
    ("medium_voltage_solar_array", Voltage::Medium),
    ("high_voltage_solar_array", Voltage::High),
];

pub const HATS: [(&str, Voltage); 3] = [
    ("lv_solar_hat", Voltage::Low),
    ("mv_solar_hat", Voltage::Medium),
    ("hv_solar_hat", Voltage::High),
];

pub fn array(id: &str) -> Option<Voltage> {
    find(&ARRAYS, id)
}

pub fn hat(id: &str) -> Option<Voltage> {
    find(&HATS, id)
}

fn find(table: &[(&str, Voltage)], id: &str) -> Option<Voltage> {
    let name = id.strip_prefix("compact_solrust:")?;
    table
        .iter()
        .find(|(id, _)| *id == name)
        .map(|(_, voltage)| *voltage)
}
