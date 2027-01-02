use mod_api::*;
use rekkit_hooks::Game;
use tc::golem::Golem;
use tc::trees::Pos;

pub(super) const ANIMALS: [&str; 5] = [
    "minecraft:cow",
    "minecraft:sheep",
    "minecraft:pig",
    "minecraft:chicken",
    "minecraft:rabbit",
];
pub(super) const KEEP: usize = 2;
const HURT: &str = "minecraft:mob_attack";

pub(super) fn adult(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(nbt) = entity.nbt(host) else {
        return false;
    };
    let baby = matches!(nbt.get(&"IsBaby".into()), Some(Tag::Byte(flag)) if *flag != 0);
    let young = matches!(nbt.get(&"Age".into()), Some(Tag::Int(age)) if *age < 0);
    !(baby || young)
}

pub(super) fn attack(game: &mut Game<'_>, golem: &Golem, at: Pos) {
    let found = game
        .level
        .entities_in(
            &*game.host,
            at.map(f64::from),
            at.map(|v| f64::from(v) + 1.0),
        )
        .unwrap_or_default();
    for entity in found {
        let kind = entity
            .kind(&*game.host)
            .map(|k| k.id(&*game.host))
            .unwrap_or_default();
        if !ANIMALS.contains(&kind.as_str()) || !adult(&mut *game.host, entity) {
            continue;
        }
        entity.hurt(game.host, HURT, golem.attack_damage() as f32, None, None);
        return;
    }
}
