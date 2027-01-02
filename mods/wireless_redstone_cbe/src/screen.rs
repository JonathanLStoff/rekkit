use crate::freq::MAX_FREQ;

pub const DYE_SLOTS: u8 = 15;
pub const WHITE_SLOT: u8 = 14;
pub const FREQ_DIGITS: usize = 4;
pub const NAME_CHARS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Simple,
    Advanced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Freq,
    Name,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub size: Size,
    pub freq: u16,
    pub freq_field: String,
    pub name_field: String,
    pub focus: Focus,
    pub slot: u8,
    pub freq_colour: Option<u8>,
    pub has_name: bool,
    pub name_taken: bool,
    pub has_dye: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    SetFreq(u16),
    SetName(String),
    RemoveName,
    SetColour(u8),
    ToggleSize,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Close,
    Inc1,
    Dec1,
    Inc10,
    Dec10,
    Inc100,
    Dec100,
    Inc1000,
    Dec1000,
    Advanced,
    Simple,
    Set,
    SetName,
    RemoveName,
    PhaseShift,
    PrevColour,
    NextColour,
    FreqField,
    NameField,
    NameList,
    DyeSlot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Control {
    pub id: Id,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub label: &'static str,
}

const fn ctl(id: Id, x: u16, y: u16, w: u16, h: u16, label: &'static str) -> Control {
    Control {
        id,
        x,
        y,
        w,
        h,
        label,
    }
}

pub const SMALL: [Control; 10] = [
    ctl(Id::Close, 157, 6, 14, 15, "x"),
    ctl(Id::Dec100, 5, 33, 26, 20, "-100"),
    ctl(Id::Dec10, 33, 33, 20, 20, "-10"),
    ctl(Id::Dec1, 55, 33, 20, 20, "-1"),
    ctl(Id::Inc1, 101, 33, 20, 20, "+1"),
    ctl(Id::Inc10, 123, 33, 20, 20, "+10"),
    ctl(Id::Inc100, 145, 33, 26, 20, "+100"),
    ctl(Id::Dec1000, 18, 55, 32, 20, "-1000"),
    ctl(Id::Inc1000, 127, 55, 32, 20, "+1000"),
    ctl(Id::Advanced, 61, 68, 54, 16, "Advanced"),
];

pub const LARGE: [Control; 20] = [
    ctl(Id::Close, 218, 5, 14, 15, "x"),
    ctl(Id::Dec100, 29, 21, 26, 20, "-100"),
    ctl(Id::Dec10, 58, 21, 20, 20, "-10"),
    ctl(Id::Dec1, 81, 21, 20, 20, "-1"),
    ctl(Id::Inc1, 135, 21, 20, 20, "+1"),
    ctl(Id::Inc10, 158, 21, 20, 20, "+10"),
    ctl(Id::Inc100, 180, 21, 26, 20, "+100"),
    ctl(Id::Dec1000, 29, 43, 32, 20, "-1000"),
    ctl(Id::Inc1000, 174, 43, 32, 20, "+1000"),
    ctl(Id::Simple, 181, 168, 50, 16, "Simple"),
    ctl(Id::Set, 143, 46, 26, 20, "set"),
    ctl(Id::SetName, 171, 84, 50, 20, "Set Name"),
    ctl(Id::RemoveName, 171, 84, 50, 20, "Remove"),
    ctl(Id::PhaseShift, 171, 141, 61, 20, "Phase Shift"),
    ctl(Id::PrevColour, 182, 123, 12, 12, "<"),
    ctl(Id::NextColour, 208, 123, 12, 12, ">"),
    ctl(Id::FreqField, 98, 47, 40, 18, ""),
    ctl(Id::NameField, 18, 86, 150, 16, ""),
    ctl(Id::NameList, 18, 105, 150, 70, ""),
    ctl(Id::DyeSlot, 193, 121, 16, 16, ""),
];

pub fn controls(size: Size) -> &'static [Control] {
    match size {
        Size::Simple => &SMALL,
        Size::Advanced => &LARGE,
    }
}

impl State {
    pub fn new(size: Size, freq: u16) -> Self {
        Self {
            size,
            freq,
            freq_field: freq.to_string(),
            name_field: String::new(),
            focus: Focus::Freq,
            slot: WHITE_SLOT,
            freq_colour: None,
            has_name: false,
            name_taken: false,
            has_dye: false,
        }
    }
}

fn parse_field(st: &State) -> Option<u16> {
    let digits = !st.freq_field.is_empty() && st.freq_field.chars().all(|c| c.is_ascii_digit());
    if !digits {
        return None;
    }
    st.freq_field.parse::<u16>().ok().filter(|n| *n <= MAX_FREQ)
}

pub fn visible(st: &State, id: Id) -> bool {
    match id {
        Id::SetName => !st.has_name,
        Id::RemoveName => st.has_name,
        _ => true,
    }
}

pub fn enabled(st: &State, id: Id) -> bool {
    if !visible(st, id) {
        return false;
    }
    match id {
        Id::Set => parse_field(st).is_some(),
        Id::SetName => !st.name_field.trim().is_empty() && !st.name_taken,
        Id::PhaseShift => {
            st.slot < WHITE_SLOT && st.freq != 0 && Some(st.slot) != st.freq_colour && st.has_dye
        }
        _ => true,
    }
}

pub fn at(st: &State, x: u16, y: u16) -> Option<Id> {
    controls(st.size)
        .iter()
        .find(|c| visible(st, c.id) && x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h)
        .map(|c| c.id)
}

fn step(st: &mut State, delta: i32) -> Option<Action> {
    let next = (i32::from(st.freq) + delta).clamp(0, i32::from(MAX_FREQ));
    let next = u16::try_from(next).unwrap_or(0);
    st.freq = next;
    st.freq_field = next.to_string();
    Some(Action::SetFreq(next))
}

pub fn press(st: &mut State, id: Id) -> Option<Action> {
    if !enabled(st, id) {
        return None;
    }
    match id {
        Id::Close => Some(Action::Close),
        Id::Inc1 => step(st, 1),
        Id::Dec1 => step(st, -1),
        Id::Inc10 => step(st, 10),
        Id::Dec10 => step(st, -10),
        Id::Inc100 => step(st, 100),
        Id::Dec100 => step(st, -100),
        Id::Inc1000 => step(st, 1000),
        Id::Dec1000 => step(st, -1000),
        Id::Set => {
            let value = parse_field(st)?;
            st.freq = value;
            Some(Action::SetFreq(value))
        }
        Id::SetName => Some(Action::SetName(st.name_field.clone())),
        Id::RemoveName => Some(Action::RemoveName),
        Id::PhaseShift => Some(Action::SetColour(st.slot)),
        Id::PrevColour => {
            st.slot = (st.slot + DYE_SLOTS - 1) % DYE_SLOTS;
            None
        }
        Id::NextColour => {
            st.slot = (st.slot + 1) % DYE_SLOTS;
            None
        }
        Id::Advanced => {
            st.size = Size::Advanced;
            Some(Action::ToggleSize)
        }
        Id::Simple => {
            st.size = Size::Simple;
            Some(Action::ToggleSize)
        }
        Id::FreqField => {
            st.focus = Focus::Freq;
            None
        }
        Id::NameField => {
            st.focus = Focus::Name;
            None
        }
        Id::NameList | Id::DyeSlot => None,
    }
}

pub fn type_char(st: &mut State, c: char) {
    if st.size != Size::Advanced || c.is_control() {
        return;
    }
    match st.focus {
        Focus::Freq => {
            if c.is_ascii_digit() && st.freq_field.len() < FREQ_DIGITS {
                st.freq_field.push(c);
            }
        }
        Focus::Name => {
            if st.name_field.chars().count() < NAME_CHARS {
                st.name_field.push(c);
            }
        }
    }
}

pub fn backspace(st: &mut State) {
    if st.size != Size::Advanced {
        return;
    }
    match st.focus {
        Focus::Freq => {
            st.freq_field.pop();
        }
        Focus::Name => {
            st.name_field.pop();
        }
    }
}

pub fn tab(st: &mut State) {
    if st.size != Size::Advanced {
        return;
    }
    st.focus = match st.focus {
        Focus::Freq => Focus::Name,
        Focus::Name => Focus::Freq,
    };
}

pub fn enter(st: &mut State) -> Option<Action> {
    if st.size != Size::Advanced {
        return None;
    }
    match st.focus {
        Focus::Freq => press(st, Id::Set),
        Focus::Name => press(st, Id::SetName),
    }
}
