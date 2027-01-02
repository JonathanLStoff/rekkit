use super::{find, Tool};
use crate::parts;

pub fn build(kind: &str, materials: &[&str]) -> Option<Tool> {
    let tool = find(kind)?;
    if tool.parts.len() != materials.len() {
        return None;
    }
    for (part, material) in tool.parts.iter().zip(materials) {
        parts::find(part)?;
        crate::materials::find(material)?;
    }
    Some(Tool {
        kind: kind.to_string(),
        materials: materials
            .iter()
            .map(|material| material.to_string())
            .collect(),
        modifiers: Vec::new(),
        luck_level: 0,
        free_modifiers: 0,
        damage: 0,
        broken: false,
        repairs: 0,
        name: None,
    })
}
