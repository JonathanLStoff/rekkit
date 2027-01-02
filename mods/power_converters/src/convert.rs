use crate::kind::Kind;
use crate::settings::Settings;

pub const FABRICATOR_UNITS: i32 = 5;
pub const LINK_EU: i32 = 2500;
pub const TANK_MB: u32 = 5000;

pub fn mj_for(eu: i32, settings: &Settings) -> f64 {
    f64::from(eu) / settings.eu_per_mj / settings.kept()
}

pub fn offered_mj(eu: i32, settings: &Settings) -> f64 {
    f64::from(eu) * settings.kept() / settings.eu_per_mj
}

pub fn eu_for(mj: f64, settings: &Settings) -> i32 {
    (mj * settings.eu_per_mj / settings.kept() - 1e-6).ceil() as i32
}

pub fn cost_eu(kind: Kind, settings: &Settings) -> i32 {
    let raw = match kind {
        Kind::OilFabricator => settings.eu_per_oil,
        Kind::LavaFabricator => settings.eu_per_lava,
        _ => return 0,
    };
    (f64::from(raw) / settings.kept()).ceil() as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Burner {
    per_step: u32,
    gain: i64,
    pulse_eu: i32,
}

impl Burner {
    pub fn of(kind: Kind, settings: &Settings) -> Option<Burner> {
        let (per_step, eu, pulse_eu) = match kind {
            Kind::GeothermalMk2 => (1, settings.lava_yield_eu, settings.geothermal_eu_per_tick),
            Kind::WaterStrainer => (
                settings.water_per_step,
                settings.water_yield_eu,
                settings.strainer_eu_per_tick,
            ),
            _ => return None,
        };
        Some(Burner {
            per_step,
            gain: (f64::from(eu) * settings.kept() * 100.0).round() as i64,
            pulse_eu,
        })
    }

    fn threshold(&self) -> i64 {
        i64::from(self.pulse_eu) * 100
    }

    pub fn burn(&self, mut liquid: u32, mut energy: i64) -> (u32, i64) {
        while energy < self.threshold() && liquid >= self.per_step {
            liquid -= self.per_step;
            energy += self.gain;
        }
        (liquid, energy)
    }

    pub fn ready(&self, energy: i64) -> i32 {
        if energy >= self.threshold() {
            self.pulse_eu
        } else {
            0
        }
    }
}
