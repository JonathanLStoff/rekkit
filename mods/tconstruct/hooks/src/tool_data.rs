use ex::materials;
use ex::tools::build::build;
use ex::tools::{self, Tool};
use mod_api::{Compound, ItemStack, Tag};
use rekkit_hooks::bridge::{custom_data, set_custom_data};
use std::collections::HashMap;

pub const TOOL_KEY: &str = "tconstruct_tool";
#[allow(dead_code)]
pub const MATERIAL_KEY: &str = "tconstruct_material";
const WOOD: &str = "wood";
const BAR_MAX: u32 = 100;
const BROKEN_SPEED: f32 = 0.1;
const COBWEB: &str = "minecraft:cobweb";
const COBWEB_SPEED: f32 = 15.0;
const LEVELS: [&str; 5] = ["wooden", "stone", "iron", "diamond", "netherite"];
const WEAPONS: [&str; 9] = [
    "broadsword",
    "longsword",
    "rapier",
    "dagger",
    "cutlass",
    "cleaver",
    "battleaxe",
    "frypan",
    "battlesign",
];

pub fn read(stack: &ItemStack) -> Option<Tool> {
    let mut data = custom_data(stack);
    let text = data.remove(TOOL_KEY)?;
    serde_json::from_str(&text).ok()
}

pub fn write(stack: &mut ItemStack, tool: &Tool) {
    let Ok(text) = serde_json::to_string(tool) else {
        return;
    };
    let mut entries = HashMap::new();
    entries.insert(TOOL_KEY.to_owned(), text);
    set_custom_data(stack, &entries, tool.name.as_deref());
    let mut patch = Compound::default();
    patch.insert("minecraft:tool".into(), Tag::Compound(rules(tool)));
    patch.insert(
        "minecraft:attribute_modifiers".into(),
        Tag::Compound(attributes(tool)),
    );
    patch.insert(
        "minecraft:custom_model_data".into(),
        Tag::Compound(model(tool.materials.iter().map(|m| colour(m)).collect())),
    );
    patch.insert(
        "minecraft:enchantments".into(),
        Tag::Compound(enchantments(tool)),
    );
    apply(stack, &patch);
    stack.set_damage(bar(tool));
}

pub fn with_rules(stack: &ItemStack) -> Option<ItemStack> {
    let has_rules = stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&"minecraft:tool".into()))
        .is_some();
    if has_rules {
        return None;
    }
    let tool = read(stack)?;
    let mut out = stack.clone();
    write(&mut out, &tool);
    Some(out)
}

#[allow(dead_code)]
pub fn material(stack: &ItemStack) -> Option<String> {
    custom_data(stack).remove(MATERIAL_KEY)
}

#[allow(dead_code)]
pub fn set_material(stack: &mut ItemStack, material: &str) {
    let mut entries = HashMap::new();
    entries.insert(MATERIAL_KEY.to_owned(), material.to_owned());
    set_custom_data(stack, &entries, None);
    let mut patch = Compound::default();
    patch.insert(
        "minecraft:custom_model_data".into(),
        Tag::Compound(model(vec![colour(material)])),
    );
    apply(stack, &patch);
}

pub fn of(stack: &ItemStack, kind: &str) -> Tool {
    read(stack)
        .or_else(|| wooden(kind))
        .unwrap_or_else(|| Tool {
            kind: kind.to_owned(),
            materials: Vec::new(),
            modifiers: Vec::new(),
            luck_level: 0,
            free_modifiers: 0,
            damage: 0,
            broken: false,
            repairs: 0,
            name: None,
        })
}

pub fn wooden(kind: &str) -> Option<Tool> {
    let parts = tools::find(kind)?.parts.len();
    let materials = vec![WOOD; parts];
    build(kind, &materials)
}

fn apply(stack: &mut ItemStack, patch: &Compound) {
    if let Err(error) = stack.apply_components(patch) {
        log::error!("a tool's components could not be written: {error:?}");
    }
}

fn colour(material: &str) -> u32 {
    materials::find(material).map_or(0, |m| m.colour)
}

fn model(colours: Vec<u32>) -> Compound {
    let list = colours.into_iter().map(|c| Tag::Int(c as i32)).collect();
    let mut out = Compound::default();
    out.insert("colors".into(), Tag::List(list));
    out
}

fn rule(blocks: &str, speed: f32, drops: bool) -> Tag {
    let mut out = Compound::default();
    out.insert("blocks".into(), Tag::String(blocks.into()));
    out.insert("speed".into(), Tag::Float(speed.to_bits()));
    out.insert("correct_for_drops".into(), Tag::Byte(i8::from(drops)));
    Tag::Compound(out)
}

fn mineable(kind: &str) -> &'static [&'static str] {
    match kind {
        "pickaxe" | "hammer" | "chisel" => &["#minecraft:mineable/pickaxe"],
        "mattock" => &["#minecraft:mineable/pickaxe", "#minecraft:mineable/shovel"],
        "shovel" | "excavator" => &["#minecraft:mineable/shovel"],
        "hatchet" | "lumber_axe" | "battleaxe" | "cleaver" => &["#minecraft:mineable/axe"],
        "scythe" => &["#minecraft:mineable/hoe"],
        "broadsword" | "longsword" | "rapier" | "dagger" | "cutlass" => {
            &[COBWEB, "#minecraft:sword_efficient"]
        }
        _ => &[],
    }
}

fn rules(tool: &Tool) -> Compound {
    let mut list = Vec::new();
    let mut default = 1.0_f32;
    if tool.broken {
        default = BROKEN_SPEED;
    } else {
        if let Some(level) = LEVELS.get(usize::from(tool.harvest_level())) {
            list.push(rule(
                &format!("#minecraft:incorrect_for_{level}_tool"),
                1.0,
                false,
            ));
        }
        let speed = tool.speed() as f32 / 100.0;
        for blocks in mineable(&tool.kind) {
            let speed = if *blocks == COBWEB {
                COBWEB_SPEED
            } else {
                speed
            };
            list.push(rule(blocks, speed, true));
        }
    }
    let mut out = Compound::default();
    out.insert("rules".into(), Tag::List(list));
    out.insert("default_mining_speed".into(), Tag::Float(default.to_bits()));
    out
}

fn attack_speed(kind: &str) -> f64 {
    match kind {
        "broadsword" | "longsword" | "rapier" | "dagger" | "cutlass" | "frypan" | "battlesign" => {
            1.6
        }
        "hatchet" | "lumber_axe" | "battleaxe" | "cleaver" => 0.8,
        "shovel" | "mattock" | "scythe" => 1.0,
        _ => 1.2,
    }
}

fn enchantments(tool: &Tool) -> Compound {
    let mut levels = Compound::default();
    if !tool.broken {
        let lapis_level = i32::from(tool.luck_level);
        if lapis_level > 0 {
            let key = if WEAPONS.contains(&tool.kind.as_str()) {
                "minecraft:looting"
            } else {
                "minecraft:fortune"
            };
            levels.insert(key.into(), Tag::Int(lapis_level));
        }
        let flags = [
            ("butter_touch", "minecraft:silk_touch"),
            ("blaze", "minecraft:fire_aspect"),
            ("smite", "minecraft:smite"),
            ("anti_spider", "minecraft:bane_of_arthropods"),
        ];
        for (modifier, enchant) in flags {
            if tool.level(modifier) > 0 {
                levels.insert(enchant.into(), Tag::Int(1));
            }
        }
    }
    let mut out = Compound::default();
    out.insert("levels".into(), Tag::Compound(levels));
    out
}

fn attributes(tool: &Tool) -> Compound {
    let mut modifiers = Vec::new();
    if !tool.broken {
        let speed = attack_speed(&tool.kind);
        let damage = f64::from(tool.attack()) - 1.0;
        modifiers.push(attribute(
            "minecraft:attack_damage",
            "tconstruct:attack_damage",
            damage,
        ));
        modifiers.push(attribute(
            "minecraft:attack_speed",
            "tconstruct:attack_speed",
            speed - 4.0,
        ));
        let knockback = 0.1 * f64::from(tool.level("piston"));
        if knockback > 0.0 {
            modifiers.push(attribute(
                "minecraft:attack_knockback",
                "tconstruct:attack_knockback",
                knockback,
            ));
        }
    }
    let mut out = Compound::default();
    out.insert("modifiers".into(), Tag::List(modifiers));
    out
}

fn attribute(kind: &str, id: &str, amount: f64) -> Tag {
    let mut out = Compound::default();
    out.insert("type".into(), Tag::String(kind.into()));
    out.insert("id".into(), Tag::String(id.into()));
    out.insert("amount".into(), Tag::Double(amount.to_bits()));
    out.insert("operation".into(), Tag::String("add_value".into()));
    out.insert("slot".into(), Tag::String("mainhand".into()));
    Tag::Compound(out)
}

fn bar(tool: &Tool) -> u32 {
    if tool.broken {
        return BAR_MAX - 1;
    }
    if tool.damage == 0 {
        return 0;
    }
    let total = u64::from(tool.durability().max(1));
    let percent = u64::from(tool.damage) * u64::from(BAR_MAX) / total;
    (percent as u32).clamp(1, BAR_MAX - 1)
}
