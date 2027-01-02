use super::Tool;
use crate::materials::{self, Material};
use crate::parts::{self, FULL, HANDLE};

fn weapon_modifier(kind: &str) -> f32 {
    match kind {
        "scythe" => 0.75,
        "rapier" => 0.8,
        "cleaver" => 1.4,
        _ => 1.0,
    }
}

fn roles(kind: &str) -> &'static [u8] {
    match kind {
        "mattock" => &[FULL, HANDLE, FULL],
        "cutlass" => &[FULL, HANDLE, HANDLE],
        "scythe" => &[FULL, HANDLE, HANDLE, HANDLE],
        "lumber_axe" | "cleaver" | "excavator" | "battleaxe" => &[FULL, HANDLE, FULL, HANDLE],
        "hammer" => &[FULL, HANDLE, FULL, FULL],
        _ => &[FULL, HANDLE],
    }
}

fn durability_modifier(kind: &str) -> f64 {
    match kind {
        "hammer" => 4.5,
        "scythe" => 3.0,
        "excavator" => 2.75,
        "lumber_axe" | "cleaver" | "battleaxe" => 2.5,
        "broadsword" => f64::from(1.2_f32),
        "rapier" => f64::from(0.7_f32),
        _ => 1.0,
    }
}

impl Tool {
    fn rows(&self) -> Vec<(u8, &'static Material)> {
        let Some(kind) = super::find(&self.kind) else {
            return Vec::new();
        };
        let roles = roles(&self.kind);
        kind.parts
            .iter()
            .zip(self.materials.iter())
            .enumerate()
            .filter_map(|(slot, (part, material))| {
                parts::find(part)?;
                let material = materials::find(material)?;
                Some((roles.get(slot).copied().unwrap_or(0), material))
            })
            .collect()
    }

    pub fn level(&self, id: &str) -> u32 {
        self.modifiers
            .iter()
            .find(|(modifier, _)| modifier == id)
            .map_or(0, |(_, level)| *level)
    }

    pub fn durability(&self) -> u32 {
        let rows = self.rows();
        let full: Vec<u32> = rows
            .iter()
            .filter(|(role, _)| *role == FULL)
            .map(|(_, material)| material.durability)
            .collect();
        let heads = full.len() as u32;
        if heads == 0 {
            return 0;
        }
        let handles: Vec<f32> = rows
            .iter()
            .filter(|(role, _)| *role == HANDLE)
            .map(|(_, material)| material.handle)
            .collect();
        let count = handles.len() as f32;
        let handle = if handles.is_empty() {
            1.0
        } else {
            handles.iter().sum::<f32>() * (0.5 + count * 0.5) / count
        };
        let base = (f64::from(full.iter().sum::<u32>() / heads)
            * (0.5 + f64::from(heads) * 0.5)
            * f64::from(handle)
            * durability_modifier(&self.kind))
        .trunc();
        let bonus = 500.0 * f64::from(self.level("diamond"));
        let modifier = 0.5 * f64::from(self.level("emerald"));
        ((base + bonus) * (modifier + 1.0)) as u32
    }

    pub fn speed(&self) -> u32 {
        let base = self
            .rows()
            .first()
            .map_or(0, |(_, material)| material.speed);
        let redstone = self.level("redstone");
        let boost = 8 + (redstone.saturating_sub(1) / 50) * 2;
        let bonus = redstone.saturating_mul(boost);
        let penalty = if self.level("butter_touch") > 0 {
            300
        } else {
            0
        };
        base.saturating_add(bonus).saturating_sub(penalty)
    }

    pub fn harvest_level(&self) -> u8 {
        self.rows()
            .first()
            .map_or(0, |(_, material)| material.harvest)
    }

    pub fn attack(&self) -> f32 {
        let base = super::find(&self.kind).map_or(0, |kind| kind.base_damage);
        let attacks: Vec<u32> = self
            .rows()
            .iter()
            .filter(|(role, _)| *role == FULL)
            .map(|(_, material)| material.attack)
            .collect();
        let heads = attacks.len().max(1) as u32;
        let mut attack = attacks.iter().sum::<u32>() / heads + base;
        if !attack.is_multiple_of(heads) {
            attack += 1;
        }
        let sharpened = (attack + self.level("sharpness") / 12) as f32;
        let mut total = (sharpened * weapon_modifier(&self.kind)).trunc();
        if self.level("butter_touch") > 0 {
            total = (total - 3.0).max(0.0);
        }
        total
    }

    pub fn reinforced(&self) -> u8 {
        let material = self
            .rows()
            .iter()
            .map(|(_, material)| material.reinforced)
            .max()
            .unwrap_or(0);
        material.saturating_add(u8::try_from(self.level("reinforced")).unwrap_or(u8::MAX))
    }
}
