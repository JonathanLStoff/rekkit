pub const FE_PER_PASS: i64 = 12_000;
pub const EU_FE_DIVISOR: i64 = 4_000;
pub const UE_WATTS_UNIT: i64 = 50;
pub const TRANSFER_DIVISOR: i64 = 120;
pub const FORCICIUM_CYCLES: u32 = 250;
pub const CELL_CYCLES: u32 = 230;
pub const CELL_MAX_LEVEL: u32 = 1_000;
pub const EXTRACTOR_BASE_TICKS: u32 = 20;
pub const EXTRACTOR_MIN_TICKS: u32 = 1;
pub const EXTRACTOR_WORK_FUEL: i64 = 4_000;
pub const EXTRACTOR_WORK_CHARGE: i64 = 200_000;
pub const EXTRACTOR_BUFFER_BASE: i64 = 1_000_000;
pub const EXTRACTOR_BUFFER_STEP: i64 = 100_000;
pub const MJ_WORK_NUM: i64 = 5;
pub const MJ_WORK_DEN: i64 = 2;
pub const CAPACITOR_BASE: i64 = 10_000_000;
pub const CAPACITOR_STEP: i64 = 2_000_000;
pub const CAPACITOR_RANGE_BASE: i64 = 8;
pub const CAPACITOR_PUSH_PERCENT: i64 = 95;
pub const CAPACITOR_PERIOD: u32 = 10;
pub const UPGRADE_MAX: u32 = 9;
pub const BOOSTER_MAX: u32 = 19;
pub const CONVERTER_IC_SIZES: [i64; 5] = [1, 32, 128, 512, 2_048];
pub const CONVERTER_IC_AMOUNT_MAX: i64 = 9;
pub const CONVERTER_UE_VOLTS: [i64; 3] = [60, 120, 240];
pub const CONVERTER_UE_AMP_MAX: i64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub fe_per_pass: i64,
    pub eu_fe_divisor: i64,
    pub ue_watts_unit: i64,
    pub transfer_divisor: i64,
    pub forcicium_cycles: u32,
    pub cell_cycles: u32,
    pub cell_max_level: u32,
    pub extractor_base_ticks: u32,
    pub extractor_min_ticks: u32,
    pub extractor_work_fuel: i64,
    pub extractor_work_charge: i64,
    pub extractor_buffer_base: i64,
    pub extractor_buffer_step: i64,
    pub mj_work_num: i64,
    pub mj_work_den: i64,
    pub capacitor_base: i64,
    pub capacitor_step: i64,
    pub capacitor_range_base: i64,
    pub capacitor_push_percent: i64,
    pub capacitor_period: u32,
    pub upgrade_max: u32,
    pub booster_max: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fe_per_pass: FE_PER_PASS,
            eu_fe_divisor: EU_FE_DIVISOR,
            ue_watts_unit: UE_WATTS_UNIT,
            transfer_divisor: TRANSFER_DIVISOR,
            forcicium_cycles: FORCICIUM_CYCLES,
            cell_cycles: CELL_CYCLES,
            cell_max_level: CELL_MAX_LEVEL,
            extractor_base_ticks: EXTRACTOR_BASE_TICKS,
            extractor_min_ticks: EXTRACTOR_MIN_TICKS,
            extractor_work_fuel: EXTRACTOR_WORK_FUEL,
            extractor_work_charge: EXTRACTOR_WORK_CHARGE,
            extractor_buffer_base: EXTRACTOR_BUFFER_BASE,
            extractor_buffer_step: EXTRACTOR_BUFFER_STEP,
            mj_work_num: MJ_WORK_NUM,
            mj_work_den: MJ_WORK_DEN,
            capacitor_base: CAPACITOR_BASE,
            capacitor_step: CAPACITOR_STEP,
            capacitor_range_base: CAPACITOR_RANGE_BASE,
            capacitor_push_percent: CAPACITOR_PUSH_PERCENT,
            capacitor_period: CAPACITOR_PERIOD,
            upgrade_max: UPGRADE_MAX,
            booster_max: BOOSTER_MAX,
        }
    }
}

impl Settings {
    pub fn fe_cost(&self, units: i64, divisor: i64) -> i64 {
        ceil_div(
            units.max(0).saturating_mul(self.fe_per_pass),
            divisor.max(1),
        )
    }

    pub fn units_for(&self, fe: i64, divisor: i64) -> i64 {
        fe.max(0).saturating_mul(divisor.max(1)) / self.fe_per_pass.max(1)
    }

    pub fn eu_divisor(&self) -> i64 {
        self.eu_fe_divisor
    }

    pub fn ue_divisor(&self) -> i64 {
        self.eu_fe_divisor.saturating_mul(self.ue_watts_unit)
    }

    pub fn cycles_for(&self, fuel: Fuel) -> u32 {
        match fuel {
            Fuel::Cell => self.cell_cycles,
            Fuel::Forcicium => self.forcicium_cycles,
            Fuel::Empty => 0,
        }
    }
}

pub fn ceil_div(a: i64, b: i64) -> i64 {
    if a <= 0 || b <= 0 {
        0
    } else {
        a.saturating_add(b - 1) / b
    }
}

pub fn percent(part: i64, whole: i64) -> i64 {
    if whole <= 0 {
        0
    } else {
        part.clamp(0, whole).saturating_mul(100) / whole
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchMode {
    #[default]
    Manual,
    Redstone,
}

pub fn switch_active(mode: SwitchMode, value: bool, redstone: bool) -> bool {
    match mode {
        SwitchMode::Manual => value,
        SwitchMode::Redstone => redstone,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkKind {
    #[default]
    Card,
    Storage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub kind: LinkKind,
    pub stored: i64,
    pub max: i64,
    pub rate: i64,
}

impl Link {
    pub fn default_rate(max: i64, s: &Settings) -> i64 {
        max.max(0) / s.transfer_divisor.max(1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShareMode {
    #[default]
    Push,
    Balance,
    Fill,
    Charge,
    Drain,
}

impl ShareMode {
    pub fn index(self) -> u8 {
        match self {
            Self::Push => 0,
            Self::Balance => 1,
            Self::Fill => 2,
            Self::Charge => 3,
            Self::Drain => 4,
        }
    }

    pub fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Balance,
            2 => Self::Fill,
            3 => Self::Charge,
            4 => Self::Drain,
            _ => Self::Push,
        }
    }

    pub fn next(self) -> Self {
        Self::from_index((self.index() + 1) % 5)
    }

    pub fn allowed(self, kind: Option<LinkKind>) -> bool {
        match self {
            Self::Charge | Self::Drain => kind == Some(LinkKind::Storage),
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capacitor {
    pub stored: i64,
    pub mode: ShareMode,
    pub switch: SwitchMode,
    pub switch_value: bool,
    pub period: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapacitorStep {
    pub active: bool,
    pub link_delta: i64,
}

impl Capacitor {
    pub fn capacity(upgrades: u32, s: &Settings) -> i64 {
        s.capacitor_base + s.capacitor_step * i64::from(upgrades.min(s.upgrade_max))
    }

    pub fn transmit_range(range_upgrades: u32, s: &Settings) -> i64 {
        s.capacitor_range_base * (i64::from(range_upgrades.min(s.upgrade_max)) + 1)
    }

    pub fn tick(
        &mut self,
        upgrades: u32,
        link: Option<Link>,
        redstone: bool,
        s: &Settings,
    ) -> CapacitorStep {
        let capacity = Self::capacity(upgrades, s);
        self.stored = self.stored.clamp(0, capacity);
        if !self.mode.allowed(link.map(|l| l.kind)) {
            self.mode = ShareMode::Push;
        }
        let active = switch_active(self.switch, self.switch_value, redstone);
        let mut step = CapacitorStep {
            active,
            link_delta: 0,
        };
        if !active {
            return step;
        }
        self.period = self.period.saturating_add(1);
        if self.period < s.capacitor_period {
            return step;
        }
        self.period = 0;
        if let Some(l) = link {
            let delta = self.plan(capacity, l, s);
            self.stored -= delta;
            step.link_delta = delta;
        }
        step
    }

    fn plan(&self, capacity: i64, l: Link, s: &Settings) -> i64 {
        let free = (l.max - l.stored).max(0);
        let rate = l.rate.max(0);
        let room = (capacity - self.stored).max(0);
        match self.mode {
            ShareMode::Push => {
                if self.stored.saturating_mul(100)
                    >= capacity.saturating_mul(s.capacitor_push_percent)
                {
                    rate.min(self.stored).min(free)
                } else {
                    0
                }
            }
            ShareMode::Balance => {
                let equal = self.stored.saturating_mul(l.max.max(0)) / capacity.max(1);
                let diff = (equal - l.stored).max(0);
                rate.min(self.stored).min(free).min(diff)
            }
            ShareMode::Fill | ShareMode::Charge => rate.min(self.stored).min(free),
            ShareMode::Drain => -rate.min(l.stored.max(0)).min(room),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fuel {
    #[default]
    Empty,
    Forcicium,
    Cell,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtractorInput {
    pub active: bool,
    pub capacity_upgrades: u32,
    pub booster: u32,
    pub mj_offered: i64,
    pub ue_watts_offered: i64,
    pub fuel: Fuel,
    pub charging_cell: Option<u32>,
    pub link_free_space: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtractorStep {
    pub take_mj: i64,
    pub take_ue_watts: i64,
    pub fe_to_link: i64,
    pub consume_fuel: bool,
    pub cell_use: bool,
    pub cell_gain: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Extractor {
    pub buffer: i64,
    pub work: i64,
    pub ticker: u32,
    pub cycles: u32,
}

impl Extractor {
    pub fn capacity(upgrades: u32, s: &Settings) -> i64 {
        s.extractor_buffer_base + s.extractor_buffer_step * i64::from(upgrades.min(s.upgrade_max))
    }

    pub fn max_work(charging: bool, s: &Settings) -> i64 {
        if charging {
            s.extractor_work_charge
        } else {
            s.extractor_work_fuel
        }
    }

    pub fn ticks_per_pass(booster: u32, s: &Settings) -> u32 {
        s.extractor_base_ticks
            .saturating_sub(booster.min(s.booster_max))
            .max(s.extractor_min_ticks)
    }

    pub fn tick(&mut self, input: &ExtractorInput, s: &Settings) -> ExtractorStep {
        let capacity = Self::capacity(input.capacity_upgrades, s);
        let max_work = Self::max_work(input.charging_cell.is_some(), s);
        self.buffer = self.buffer.clamp(0, capacity);
        self.work = self.work.clamp(0, max_work);
        if input.fuel == Fuel::Empty {
            self.cycles = 0;
        }
        let mut step = ExtractorStep::default();
        if input.active {
            step.take_mj = self.take_mj(input.mj_offered, max_work, s);
            step.take_ue_watts = self.take_ue(input.ue_watts_offered, max_work, s);
        }
        self.ticker = self.ticker.saturating_add(1);
        if self.ticker < Self::ticks_per_pass(input.booster, s) {
            return step;
        }
        self.ticker = 0;
        let transfer = (capacity / s.transfer_divisor.max(1))
            .min(self.buffer)
            .min(input.link_free_space.max(0));
        self.buffer -= transfer;
        step.fe_to_link = transfer;
        if !input.active || self.work < max_work - 1 {
            return step;
        }
        if let Some(level) = input.charging_cell {
            if level < s.cell_max_level {
                self.work = 0;
                step.cell_gain = true;
            }
        } else if input.fuel != Fuel::Empty && self.buffer.saturating_add(s.fe_per_pass) <= capacity
        {
            self.work = 0;
            self.buffer += s.fe_per_pass;
            self.cycles = self.cycles.saturating_add(1);
            if self.cycles >= s.cycles_for(input.fuel) {
                self.cycles = 0;
                step.consume_fuel = input.fuel == Fuel::Forcicium;
                step.cell_use = input.fuel == Fuel::Cell;
            }
        }
        step
    }

    fn take_mj(&mut self, offered: i64, max_work: i64, s: &Settings) -> i64 {
        let num = s.mj_work_num.max(1);
        let den = s.mj_work_den.max(1);
        let need = (max_work - self.work).max(0);
        let taken = (need.saturating_mul(den) / num).min(offered.max(0));
        let taken = taken - taken % den;
        self.work += taken / den * num;
        taken
    }

    fn take_ue(&mut self, offered: i64, max_work: i64, s: &Settings) -> i64 {
        let unit = s.ue_watts_unit.max(1);
        let need = (max_work - self.work).max(0);
        let taken = need.saturating_mul(unit).min(offered.max(0));
        let taken = taken - taken % unit;
        self.work += taken / unit;
        taken
    }

    pub fn work_percent(&self, charging: bool, s: &Settings) -> i64 {
        percent(self.work, Self::max_work(charging, s))
    }

    pub fn buffer_percent(&self, upgrades: u32, s: &Settings) -> i64 {
        percent(self.buffer, Self::capacity(upgrades, s))
    }

    pub fn fuel_bar(&self, fuel: Fuel, px: i64, s: &Settings) -> i64 {
        let needed = i64::from(s.cycles_for(fuel));
        if needed == 0 {
            0
        } else {
            px * i64::from(self.cycles).min(needed) / needed
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForciciumCell {
    pub level: u32,
    pub active: bool,
}

impl ForciciumCell {
    pub fn toggle(&mut self) {
        self.active = !self.active;
    }

    pub fn pull(&mut self, has_item: bool, s: &Settings) -> bool {
        if self.active && has_item && self.level < s.cell_max_level {
            self.level += 1;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Converter {
    pub switch: SwitchMode,
    pub switch_value: bool,
    pub ic_on: bool,
    pub ic_size: usize,
    pub ic_amount: i64,
    pub ue_on: bool,
    pub ue_volt: usize,
    pub ue_amp: i64,
}

impl Default for Converter {
    fn default() -> Self {
        Self {
            switch: SwitchMode::default(),
            switch_value: false,
            ic_on: false,
            ic_size: 0,
            ic_amount: 1,
            ue_on: false,
            ue_volt: 0,
            ue_amp: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConverterStep {
    pub fe_taken: i64,
    pub eu_sent: i64,
    pub ue_watts: i64,
}

impl Converter {
    pub fn edit_allowed(&self) -> bool {
        !self.ic_on && !self.ue_on
    }

    pub fn tick(
        &self,
        fe_available: i64,
        eu_accepts: i64,
        ue_request_watts: i64,
        redstone: bool,
        s: &Settings,
    ) -> ConverterStep {
        let mut step = ConverterStep::default();
        if !switch_active(self.switch, self.switch_value, redstone) {
            return step;
        }
        let mut fe = fe_available.max(0);
        if self.ic_on {
            let size = CONVERTER_IC_SIZES.get(self.ic_size).copied().unwrap_or(1);
            let want = size * self.ic_amount.clamp(1, CONVERTER_IC_AMOUNT_MAX);
            let budget = s.units_for(fe, s.eu_divisor());
            let eu = want.min(eu_accepts.max(0)).min(budget);
            let eu = eu - eu % size;
            let cost = s.fe_cost(eu, s.eu_divisor());
            step.eu_sent = eu;
            step.fe_taken += cost;
            fe -= cost;
        }
        if self.ue_on {
            let volt = CONVERTER_UE_VOLTS.get(self.ue_volt).copied().unwrap_or(60);
            let want = volt * self.ue_amp.clamp(1, CONVERTER_UE_AMP_MAX);
            let watts = want
                .min(ue_request_watts.max(0))
                .min(s.units_for(fe, s.ue_divisor()));
            step.ue_watts = watts;
            step.fe_taken += s.fe_cost(watts, s.ue_divisor());
        }
        step
    }
}
