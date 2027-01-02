pub mod bows;
pub mod dispenser;
pub mod dynamite;
pub mod fire_rod;
pub mod flail;
pub mod guns;
pub mod melee;
pub mod place;
pub mod settings;
pub mod warhammer;

use ferris_weaponry::MOD_ID;
use ferris_weaponry::weapons::Material;
use mod_api::*;

const BY_MATERIAL: [&str; 6] = [
    "spear",
    "halberd",
    "battleaxe",
    "warhammer",
    "knife",
    "flail",
];
const SINGLE: [&str; 18] = [
    "javelin",
    "musket",
    "musket_bayonet",
    "musket_barrel",
    "musket_round",
    "crossbow",
    "crossbow_bolt",
    "blowgun",
    "poisonous_dart",
    "dynamite",
    "fire_rod",
    "cannon",
    "cannon_ball",
    "blunderbuss",
    "blunderbuss_shot",
    "blunderbuss_barrel",
    "training_dummy",
    "gun_stock",
];

pub fn allowed(item: &str) -> bool {
    settings::settings().item_on(item)
}

pub fn register(r: &mut dyn Registrar) {
    melee::register(r);
    warhammer::register(r);
    flail::register(r);
    guns::register(r);
    bows::register(r);
    dynamite::register(r);
    fire_rod::register(r);
    place::register(r);
    dispenser::register(r);
}

fn all() -> impl Iterator<Item = String> {
    let by_material = BY_MATERIAL.into_iter().flat_map(|family| {
        Material::ALL
            .into_iter()
            .map(move |material| format!("{MOD_ID}:{}_{family}", material.prefix()))
    });
    by_material.chain(SINGLE.into_iter().map(|name| format!("{MOD_ID}:{name}")))
}

pub fn edit_creative_tab(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    let off = all()
        .filter(|id| !allowed(id))
        .filter_map(|id| host.item_key(&Identifier::parse(&id).ok()?))
        .map(|item| CreativeTabEdit::Remove {
            stack: ItemStack::of(item),
        });
    event.edits.extend(off);
}

pub fn choose_recipe(event: &mut CraftingRecipeChoiceEvent<'_>) {
    let chosen = event.recipes.get(event.choice as usize);
    if chosen.is_none_or(|recipe| allowed(recipe)) {
        return;
    }
    if let Some(other) = event.recipes.iter().position(|recipe| allowed(recipe)) {
        event.choice = other as u32;
    }
}

pub fn refuse_craft(host: &dyn ServerHost, result: &mut Option<ItemStack>) {
    if result
        .as_ref()
        .is_some_and(|stack| !allowed(&stack.item().id(host)))
    {
        *result = None;
    }
}
