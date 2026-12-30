//! Circuit boards: the circuits, the layouts they are soldered in, and what a board carries.

use crate::farm::logic::{Kind, Logic};
use serde::{Deserialize, Serialize};

/// What a layout's boards go into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Socket {
    Engine,
    Machine,
    Farm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    Engine,
    Machine,
    Managed,
    Manual,
}

impl Layout {
    pub const ALL: [Self; 4] = [Self::Engine, Self::Machine, Self::Managed, Self::Manual];

    pub fn uid(self) -> &'static str {
        match self {
            Self::Engine => "forestry.engine.tin",
            Self::Machine => "forestry.machine.upgrade",
            Self::Managed => "forestry.farms.managed",
            Self::Manual => "forestry.farms.manual",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Engine => "Electrical Engine",
            Self::Machine => "Machine Upgrade",
            Self::Managed => "Managed Farm",
            Self::Manual => "Manual Farm",
        }
    }

    pub fn socket(self) -> Socket {
        match self {
            Self::Engine => Socket::Engine,
            Self::Machine => Socket::Machine,
            Self::Managed | Self::Manual => Socket::Farm,
        }
    }

    pub fn of(uid: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|layout| layout.uid() == uid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Circuit {
    Choke,
    Efficiency,
    Boost1,
    Boost2,
    Speed1,
    Speed2,
    Thrift,
    Farm(Logic),
}

/// (layout, tube, circuit): what a tube soldered in a layout makes (`SolderManager.addRecipe`).
const RECIPES: [(Layout, &str, Circuit); 23] = {
    const fn farm(kind: Kind, manual: bool) -> Circuit {
        Circuit::Farm(Logic { kind, manual })
    }
    [
        (Layout::Engine, "copper", Circuit::Choke),
        (Layout::Engine, "tin", Circuit::Boost1),
        (Layout::Engine, "bronze", Circuit::Boost2),
        (Layout::Engine, "iron", Circuit::Efficiency),
        (Layout::Machine, "emerald", Circuit::Speed1),
        (Layout::Machine, "blaze", Circuit::Speed2),
        (Layout::Machine, "gold", Circuit::Thrift),
        (Layout::Managed, "copper", farm(Kind::Arboreal, false)),
        (Layout::Managed, "tin", farm(Kind::Peat, false)),
        (Layout::Managed, "bronze", farm(Kind::Cereal, false)),
        (Layout::Managed, "iron", farm(Kind::Vegetable, false)),
        (Layout::Managed, "blaze", farm(Kind::Infernal, false)),
        (Layout::Managed, "apatite", farm(Kind::Shroom, false)),
        (Layout::Manual, "copper", farm(Kind::Orchard, false)),
        (Layout::Manual, "tin", farm(Kind::Peat, true)),
        (Layout::Manual, "bronze", farm(Kind::Cereal, true)),
        (Layout::Manual, "iron", farm(Kind::Vegetable, true)),
        (Layout::Manual, "gold", farm(Kind::Succulent, true)),
        (Layout::Manual, "diamond", farm(Kind::Reeds, true)),
        (Layout::Manual, "obsidian", farm(Kind::Gourd, true)),
        (Layout::Manual, "apatite", farm(Kind::Shroom, true)),
        (Layout::Manual, "lapis", farm(Kind::Cocoa, false)),
        (Layout::Manual, "rubber", farm(Kind::Rubber, false)),
    ]
};

impl Circuit {
    /// What a tube makes in a layout, if anything.
    pub fn from_tube(layout: Layout, item: &str) -> Option<Self> {
        let tube = item.strip_prefix("forestry:electron_tube_")?;
        let mut known = RECIPES.iter();
        let found = known.find(|(of, metal, _)| *of == layout && *metal == tube);
        found.map(|(_, _, circuit)| *circuit)
    }

    pub fn uid(self) -> String {
        let name = match self {
            Self::Choke => "electric.choke.1",
            Self::Efficiency => "electric.efficiency.1",
            Self::Boost1 => "electric.boost.1",
            Self::Boost2 => "electric.boost.2",
            Self::Speed1 => "machine.speed.boost.1",
            Self::Speed2 => "machine.speed.boost.2",
            Self::Thrift => "machine.efficiency.1",
            Self::Farm(Logic { kind, manual }) => {
                let how = if manual { "manual" } else { "managed" };
                return format!("forestry.{how}{kind:?}");
            }
        };
        format!("forestry.{name}")
    }

    pub fn of(uid: &str) -> Option<Self> {
        let mut all = RECIPES.iter().map(|(_, _, circuit)| *circuit);
        all.find(|circuit| circuit.uid() == uid)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Choke => "Electric Choke",
            Self::Efficiency => "Electric Efficiency",
            Self::Boost1 => "Electric Boost I",
            Self::Boost2 => "Electric Boost II",
            Self::Speed1 => "Speed Boost I",
            Self::Speed2 => "Speed Boost II",
            Self::Thrift => "Machine Efficiency",
            Self::Farm(logic) => logic.name(),
        }
    }

    pub fn tooltip(self) -> &'static [&'static str] {
        match self {
            Self::Choke => &["-10 RF/t output", "-2 EU/t intake"],
            Self::Efficiency => &["-1 EU/t intake"],
            Self::Boost1 => &["+20 RF/t output", "+7 EU/t intake"],
            Self::Boost2 => &["+40 RF/t output", "+15 EU/t intake"],
            Self::Speed1 => &["+12.5% speed", "+5% power usage"],
            Self::Speed2 => &["+25% speed", "+10% power usage"],
            Self::Thrift => &["-10% power usage"],
            Self::Farm(_) => &[],
        }
    }

    /// How many of it one board may carry.
    pub fn limit(self) -> usize {
        match self {
            Self::Choke | Self::Efficiency => 1,
            Self::Boost1 | Self::Boost2 => 2,
            _ => 4,
        }
    }

    pub fn farm(self) -> Option<Logic> {
        match self {
            Self::Farm(logic) => Some(logic),
            _ => None,
        }
    }

    /// (speed, power) a circuit adds to a machine, as parts of one.
    pub fn upgrade(self) -> (f64, f64) {
        match self {
            Self::Speed1 => (0.125, 0.05),
            Self::Speed2 => (0.25, 0.1),
            Self::Thrift => (0.0, -0.1),
            _ => (0.0, 0.0),
        }
    }
}

/// How many circuits a board item carries.
pub fn sockets(item: &str) -> Option<usize> {
    Some(match item.strip_prefix("forestry:circuit_board_")? {
        "basic" => 1,
        "enhanced" => 2,
        "refined" => 3,
        "intricate" => 4,
        _ => return None,
    })
}

/// A soldered board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    /// The board's own item.
    pub item: String,
    pub layout: Layout,
    pub circuits: [Option<Circuit>; 4],
}

const LAYOUT: &str = "LY";

impl Board {
    /// The board an item with this custom data is; None for a blank one or another item.
    pub fn read(item: &str, data: impl Fn(&str) -> Option<String>) -> Option<Self> {
        sockets(item)?;
        Some(Self {
            item: item.to_string(),
            layout: Layout::of(&data(LAYOUT)?)?,
            circuits: std::array::from_fn(|i| Circuit::of(&data(&format!("CA.I{i}"))?)),
        })
    }

    /// The board as its item's custom data.
    pub fn data(&self) -> Vec<(String, String)> {
        let circuits = self.circuits.iter().enumerate();
        let circuits =
            circuits.filter_map(|(i, circuit)| Some((format!("CA.I{i}"), (*circuit)?.uid())));
        std::iter::once((LAYOUT.to_string(), self.layout.uid().to_string()))
            .chain(circuits)
            .collect()
    }

    /// The board as numbers for a screen: its size, its layout and its circuits, each from 1.
    pub fn codes(board: Option<&Self>) -> [i32; 6] {
        let mut codes = [0; 6];
        let Some(board) = board else {
            return codes;
        };
        codes[0] = sockets(&board.item).unwrap_or(0) as i32;
        codes[1] = board.layout as i32 + 1;
        for (code, circuit) in codes[2..].iter_mut().zip(board.circuits) {
            let at = RECIPES
                .iter()
                .position(|(_, _, known)| Some(*known) == circuit);
            *code = at.map_or(0, |at| at as i32 + 1);
        }
        codes
    }

    pub fn of_codes(codes: &[i32]) -> Option<Self> {
        let at = |i: usize| usize::try_from(codes.get(i)? - 1).ok();
        const ITEMS: [&str; 4] = ["basic", "enhanced", "refined", "intricate"];
        Some(Self {
            item: format!("forestry:circuit_board_{}", ITEMS.get(at(0)?)?),
            layout: *Layout::ALL.get(at(1)?)?,
            circuits: std::array::from_fn(|i| Some(RECIPES.get(at(i + 2)?)?.2)),
        })
    }

    /// (EU in, RF out) a tick that the circuits add to an electrical engine.
    pub fn electric(&self) -> (i32, i32) {
        let circuits = self.circuits.iter().flatten();
        circuits.fold((0, 0), |(eu, rf), circuit| {
            let (more_eu, more_rf) = match circuit {
                Circuit::Choke => (-2, -10),
                Circuit::Efficiency => (-1, 0),
                Circuit::Boost1 => (7, 20),
                Circuit::Boost2 => (15, 40),
                _ => (0, 0),
            };
            (eu + more_eu, rf + more_rf)
        })
    }

    /// (speed, power) of a machine with this board, as factors.
    pub fn upgrades(&self) -> (f64, f64) {
        let circuits = self.circuits.iter().flatten();
        circuits.fold((1.0, 1.0), |(speed, power), circuit| {
            let (faster, dearer) = circuit.upgrade();
            (speed + faster, power + dearer)
        })
    }
}
