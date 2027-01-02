//! The metal bows. Draw and arrow speed are the vanilla bow's (the original's speed multiplier 2.0 is vanilla's);
//! only the arrow's base damage differs. The metal shears and fishing rods do what vanilla's do.

use mod_api::*;
use rekkit_hooks::game;

/// Each metal's attack damage D: its bow's arrows do 1 + D/8 times a vanilla arrow's damage.
const METALS: [(&str, f64); 9] = [
    ("copper", 0.75),
    ("tin", 1.0),
    ("silver", 1.5),
    ("lead", 1.0),
    ("nickel", 2.5),
    ("electrum", 0.5),
    ("invar", 3.0),
    ("bronze", 2.0),
    ("platinum", 4.0),
];
/// A vanilla arrow's base damage; Power adds to it on the hit, as in the original.
const ARROW_DAMAGE: f64 = 2.0;

/// `entity_join_level`: an arrow just shot by one of the bows gets the metal's base damage.
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.loaded_from_disk
        || !matches!(event.kind, "minecraft:arrow" | "minecraft:spectral_arrow")
    {
        return;
    }
    let Some(arrow) = host.entity(event.entity) else {
        return;
    };
    let Some(nbt) = arrow.nbt(host) else {
        return;
    };
    let Some(Tag::Compound(weapon)) = nbt.get(&"weapon".into()) else {
        return;
    };
    let Some(Tag::String(id)) = weapon.get(&"id".into()) else {
        return;
    };
    let id = id.to_string_lossy();
    let metal = id
        .strip_prefix("thermal_rustpansion:")
        .and_then(|item| item.strip_suffix("_bow"));
    let Some(&(_, damage)) = METALS.iter().find(|(name, _)| Some(*name) == metal) else {
        return;
    };
    // Set, not multiplied: an arrow joining again (through a portal) stays as it is.
    let mut change = Compound::default();
    change.insert(
        "damage".into(),
        Tag::Double((ARROW_DAMAGE * (1.0 + damage / 8.0)).to_bits()),
    );
    arrow.merge_nbt(host, change);
}

/// The abilities of a vanilla tool, by their prefix: the engine gives them to vanilla's own item only.
struct Acts(&'static str);

#[mod_api::horizon_part]
impl ItemPart for Acts {
    fn can_perform_action(&self, _: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        event.can_perform |= event.ability.starts_with(self.0);
    }
}

/// `loot_drops`: a block broken with metal shears drops what vanilla's shears get from it; its loot table asks for
/// vanilla's own item.
pub fn sheared(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
    let (Some((pos, _)), Some(tool)) = (event.context.block, event.context.tool) else {
        return;
    };
    let id = tool.item().id(&*host);
    if !METALS.iter().any(|(metal, _)| {
        id.strip_prefix("thermal_rustpansion:")
            .and_then(|item| item.strip_suffix("_shears"))
            == Some(*metal)
    }) {
        return;
    }
    let shears = game::known_key(VANILLA_SHEARS).and_then(|key| ItemStack::new(key, 1));
    let level = host.level(host.dimension());
    if let (Some(shears), Some(level)) = (shears, level)
        && let Ok(Some(drops)) = level.block_drops(host, pos, Some(&shears), None)
        && !drops.is_empty()
    {
        *event.drops = drops;
    }
}

const VANILLA_SHEARS: &str = "minecraft:shears";

pub fn register(r: &mut dyn Registrar) {
    let shears = r.item_key(VANILLA_SHEARS);
    game::remember(VANILLA_SHEARS, shears);
    for (metal, _) in METALS {
        for (tool, acts) in [("shears", "shears_"), ("fishing_rod", "fishing_rod_cast")] {
            let key = r.item_key(&format!("thermal_rustpansion:{metal}_{tool}"));
            r.item_part(key, Acts(acts));
        }
    }
}
