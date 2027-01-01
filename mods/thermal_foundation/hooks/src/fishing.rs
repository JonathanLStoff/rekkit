use mod_api::{GetEnchantmentLevelEvent, Identifier, ItemKey, Registrar};
use std::sync::OnceLock;
use tf::tools::{METALS, VANILLA_TOOLS, fishing_luck, fishing_speed};

static RODS: OnceLock<Vec<(ItemKey, i32, i32)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let rods = METALS
        .iter()
        .map(|m| (m.name, m.harvest, m.speed))
        .chain(
            VANILLA_TOOLS
                .iter()
                .filter(|t| t.name != "wood")
                .map(|t| (t.name, t.harvest, t.speed)),
        )
        .map(|(name, harvest, speed)| {
            let key = r.item_key(&format!("thermal_foundation:{name}_fishing_rod"));
            (key, fishing_luck(harvest), fishing_speed(speed))
        })
        .collect();
    let _ = RODS.set(rods);
}

pub fn enchantment_level(event: &mut GetEnchantmentLevelEvent<'_>) {
    let Some(rods) = RODS.get() else {
        return;
    };
    let item = event.stack.item();
    let Some(&(_, luck, speed)) = rods.iter().find(|(key, _, _)| *key == item) else {
        return;
    };
    let lure = Identifier::parse("minecraft:lure").unwrap();
    let luck_of_the_sea = Identifier::parse("minecraft:luck_of_the_sea").unwrap();
    let lure_level = event.enchantments.level(&lure);
    event.enchantments.set(lure, lure_level + speed as u32);
    let luck_level = event.enchantments.level(&luck_of_the_sea);
    event
        .enchantments
        .set(luck_of_the_sea, luck_level + luck as u32);
}
