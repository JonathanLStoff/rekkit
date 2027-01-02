#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub tax_percent: f64,
    pub eu_per_mj: f64,
    pub eu_per_oil: i32,
    pub eu_per_lava: i32,
    pub lava_yield_eu: i32,
    pub geothermal_eu_per_tick: i32,
    pub water_per_step: u32,
    pub water_yield_eu: i32,
    pub strainer_eu_per_tick: i32,
    pub jetpack_fuel_per_mb: i32,
}

impl Settings {
    pub const DEFAULT: Settings = Settings {
        tax_percent: 5.0,
        eu_per_mj: 2.5,
        eu_per_oil: 50,
        eu_per_lava: 50,
        lava_yield_eu: 50,
        geothermal_eu_per_tick: 20,
        water_per_step: 2,
        water_yield_eu: 1,
        strainer_eu_per_tick: 2,
        jetpack_fuel_per_mb: 468,
    };

    pub fn sane(self) -> Self {
        let d = Self::DEFAULT;
        Settings {
            tax_percent: if self.tax_percent.is_finite() {
                self.tax_percent.clamp(0.0, 50.0)
            } else {
                d.tax_percent
            },
            eu_per_mj: if self.eu_per_mj.is_finite() {
                self.eu_per_mj.max(1.0)
            } else {
                d.eu_per_mj
            },
            eu_per_oil: self.eu_per_oil.max(1),
            eu_per_lava: self.eu_per_lava.max(1),
            lava_yield_eu: self.lava_yield_eu.max(1),
            geothermal_eu_per_tick: self.geothermal_eu_per_tick.max(1),
            water_per_step: self.water_per_step.max(1),
            water_yield_eu: self.water_yield_eu.max(1),
            strainer_eu_per_tick: self.strainer_eu_per_tick.max(1),
            jetpack_fuel_per_mb: self.jetpack_fuel_per_mb.max(1),
        }
    }

    pub fn kept(&self) -> f64 {
        1.0 - self.tax_percent / 100.0
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}
