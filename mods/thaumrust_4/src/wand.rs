use crate::aspect::{is_primal, AspectList};
use crate::focus::FocusStack;
use serde::{Deserialize, Serialize};

const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refill {
    None,
    Aspect(&'static str),
    AllPrimals,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Discount {
    pub aer: f64,
    pub other: f64,
}

impl Discount {
    pub fn of(self, tag: &str) -> f64 {
        if tag == "aer" {
            self.aer
        } else {
            self.other
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cap {
    pub id: &'static str,
    pub discount: f64,
    pub specials: &'static [&'static str],
    pub special_discount: f64,
    pub craft_cost: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rod {
    pub id: &'static str,
    pub capacity: i32,
    pub craft_cost: i32,
    pub refill: Refill,
    pub glow: bool,
    pub staff: bool,
}

const fn rod(
    id: &'static str,
    capacity: i32,
    craft_cost: i32,
    refill: Refill,
    glow: bool,
    staff: bool,
) -> Rod {
    Rod {
        id,
        capacity,
        craft_cost,
        refill,
        glow,
        staff,
    }
}

pub const VIS: i32 = 100;

pub const CAPS: &[Cap] = &[
    Cap {
        id: "iron",
        discount: 1.1,
        specials: &[],
        special_discount: 1.0,
        craft_cost: 1,
    },
    Cap {
        id: "gold",
        discount: 1.0,
        specials: &[],
        special_discount: 1.0,
        craft_cost: 3,
    },
    Cap {
        id: "copper",
        discount: 1.1,
        specials: &["ordo", "perditio"],
        special_discount: 1.0,
        craft_cost: 2,
    },
    Cap {
        id: "silver",
        discount: 1.0,
        specials: &["aer", "terra", "ignis", "aqua"],
        special_discount: 0.95,
        craft_cost: 4,
    },
    Cap {
        id: "thaumium",
        discount: 0.9,
        specials: &[],
        special_discount: 1.0,
        craft_cost: 6,
    },
    Cap {
        id: "void",
        discount: 0.8,
        specials: &[],
        special_discount: 1.0,
        craft_cost: 9,
    },
];

pub const RODS: &[Rod] = &[
    rod("wood", 25, 1, Refill::None, false, false),
    rod("greatwood", 50, 3, Refill::None, false, false),
    rod("silverwood", 100, 9, Refill::None, false, false),
    rod("obsidian", 75, 6, Refill::Aspect("terra"), false, false),
    rod("blaze", 75, 6, Refill::Aspect("ignis"), true, false),
    rod("icy", 75, 6, Refill::Aspect("aqua"), false, false),
    rod("quartz", 75, 6, Refill::Aspect("ordo"), false, false),
    rod("reed", 75, 6, Refill::Aspect("aer"), false, false),
    rod("bone", 75, 6, Refill::Aspect("perditio"), false, false),
    rod("greatwood_staff_core", 125, 8, Refill::None, false, true),
    rod("silverwood_staff_core", 250, 24, Refill::None, false, true),
    rod(
        "obsidian_staff_core",
        175,
        14,
        Refill::Aspect("terra"),
        false,
        true,
    ),
    rod(
        "blaze_staff_core",
        175,
        14,
        Refill::Aspect("ignis"),
        true,
        true,
    ),
    rod(
        "icy_staff_core",
        175,
        14,
        Refill::Aspect("aqua"),
        false,
        true,
    ),
    rod(
        "quartz_staff_core",
        175,
        14,
        Refill::Aspect("ordo"),
        false,
        true,
    ),
    rod(
        "reed_staff_core",
        175,
        14,
        Refill::Aspect("aer"),
        false,
        true,
    ),
    rod(
        "bone_staff_core",
        175,
        14,
        Refill::Aspect("perditio"),
        false,
        true,
    ),
    rod(
        "primal_staff_core",
        250,
        32,
        Refill::AllPrimals,
        false,
        true,
    ),
];

pub fn find_cap(id: &str) -> Option<&'static Cap> {
    CAPS.iter().find(|c| c.id == id)
}

pub fn find_rod(id: &str) -> Option<&'static Rod> {
    RODS.iter().find(|r| r.id == id)
}

fn primal_index(tag: &str) -> Option<usize> {
    if !is_primal(tag) {
        return None;
    }
    PRIMALS.iter().position(|p| *p == tag)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wand {
    pub cap: String,
    pub rod: String,
    pub sceptre: bool,
    pub vis: [i32; 6],
    pub focus: Option<FocusStack>,
}

impl Wand {
    pub fn assemble(cap: &str, rod: &str, sceptre: bool) -> Option<(Wand, AspectList)> {
        let c = find_cap(cap)?;
        let r = find_rod(rod)?;
        if c.id == "iron" && r.id == "wood" {
            return None;
        }
        let per = if sceptre {
            c.craft_cost * r.craft_cost * 3 / 2
        } else {
            c.craft_cost * r.craft_cost
        };
        let mut cost = AspectList::new();
        for tag in PRIMALS {
            cost.add(tag, per * 100);
        }
        let wand = Wand {
            cap: cap.to_owned(),
            rod: rod.to_owned(),
            sceptre,
            vis: [0; 6],
            focus: None,
        };
        Some((wand, cost))
    }

    pub fn cap_data(&self) -> Option<&'static Cap> {
        find_cap(&self.cap)
    }

    pub fn rod_data(&self) -> Option<&'static Rod> {
        find_rod(&self.rod)
    }

    pub fn capacity(&self) -> i32 {
        match self.rod_data() {
            Some(rod) => rod.capacity * if self.sceptre { 150 } else { 100 },
            None => 0,
        }
    }

    pub fn cost_modifier(&self, tag: &str, other_discount: Discount) -> f64 {
        let base = match self.cap_data() {
            Some(c) if c.specials.contains(&tag) => c.special_discount,
            Some(c) => c.discount,
            None => 1.0,
        };
        let sceptre = if self.sceptre { 0.1 } else { 0.0 };
        (base - other_discount.of(tag) - sceptre).max(0.1)
    }

    pub fn price(&self, cost: &AspectList, other_discount: Discount) -> AspectList {
        let mut out = AspectList::new();
        for (tag, amount) in cost.iter() {
            let m = self.cost_modifier(tag, other_discount);
            out.add(tag, (f64::from(amount) * m) as i32);
        }
        out
    }

    pub fn can_pay(&self, cost: &AspectList, other_discount: Discount) -> bool {
        self.price(cost, other_discount)
            .iter()
            .all(|(tag, amount)| match primal_index(tag) {
                Some(i) => self.vis[i] >= amount,
                None => amount <= 0,
            })
    }

    pub fn pay(&mut self, cost: &AspectList, other_discount: Discount) -> bool {
        if !self.can_pay(cost, other_discount) {
            return false;
        }
        for (tag, amount) in self.price(cost, other_discount).iter() {
            if let Some(i) = primal_index(tag) {
                self.vis[i] -= amount;
            }
        }
        true
    }

    pub fn add_vis(&mut self, tag: &str, amount: i32) -> i32 {
        let Some(i) = primal_index(tag) else {
            return amount;
        };
        let room = (self.capacity() - self.vis[i]).max(0);
        let added = amount.clamp(0, room);
        self.vis[i] += added;
        amount - added
    }

    pub fn room_whole(&self, tag: &str) -> i32 {
        let Some(i) = primal_index(tag) else {
            return 0;
        };
        ((self.capacity() - self.vis[i]).max(0) + VIS - 1) / VIS
    }

    pub fn refill_step(&mut self, tick: u64) -> bool {
        let Some(rod) = self.rod_data() else {
            return false;
        };
        let threshold = self.capacity() / 10;
        match rod.refill {
            Refill::None => false,
            Refill::Aspect(tag) => {
                if !tick.is_multiple_of(200) {
                    return false;
                }
                let Some(i) = primal_index(tag) else {
                    return false;
                };
                if self.vis[i] >= threshold {
                    return false;
                }
                self.vis[i] += VIS;
                true
            }
            Refill::AllPrimals => {
                if !tick.is_multiple_of(50) {
                    return false;
                }
                let pick = (0..PRIMALS.len())
                    .filter(|&i| self.vis[i] < threshold)
                    .min_by_key(|&i| self.vis[i]);
                match pick {
                    Some(i) => {
                        self.vis[i] += VIS;
                        true
                    }
                    None => false,
                }
            }
        }
    }
}
