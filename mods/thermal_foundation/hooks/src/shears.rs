use mod_api::*;

const METALS: [&str; 13] = [
    "bronze", "copper", "diamond", "electrum", "gold", "invar", "lead", "nickel", "platinum",
    "silver", "stone", "tin", "wood",
];

struct Shears;

#[mod_api::horizon_part]
impl ItemPart for Shears {
    fn can_perform_action(&self, _: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        event.can_perform |= event.ability.starts_with("shears_");
    }
}

pub fn register(r: &mut dyn Registrar) {
    for metal in METALS {
        let key = r.item_key(&format!("thermal_foundation:{metal}_shears"));
        r.item_part(key, Shears);
    }
}
