#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    EngineLv,
    EngineMv,
    EngineHv,
    OilFabricator,
    EnergyLink,
    LavaFabricator,
    GeothermalMk2,
    WaterStrainer,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::EngineLv,
        Kind::EngineMv,
        Kind::EngineHv,
        Kind::OilFabricator,
        Kind::EnergyLink,
        Kind::LavaFabricator,
        Kind::GeothermalMk2,
        Kind::WaterStrainer,
    ];

    pub const ENGINES: [Kind; 3] = [Kind::EngineLv, Kind::EngineMv, Kind::EngineHv];

    pub fn name(self) -> &'static str {
        match self {
            Kind::EngineLv => "engine_generator_lv",
            Kind::EngineMv => "engine_generator_mv",
            Kind::EngineHv => "engine_generator_hv",
            Kind::OilFabricator => "oil_fabricator",
            Kind::EnergyLink => "energy_link",
            Kind::LavaFabricator => "lava_fabricator",
            Kind::GeothermalMk2 => "geothermal_mk2",
            Kind::WaterStrainer => "water_strainer",
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn pulse_eu(self) -> i32 {
        match self {
            Kind::EngineLv => 30,
            Kind::EngineMv => 120,
            Kind::EngineHv => 510,
            _ => 0,
        }
    }

    pub fn capacity_mj(self) -> f64 {
        match self {
            Kind::EngineLv => 100.0,
            Kind::EngineMv => 1000.0,
            Kind::EngineHv => 10000.0,
            _ => 0.0,
        }
    }
}
