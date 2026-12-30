//! Glue for the hostile mobs: each file registers its own.

use crate::glue::config;
use mod_api::*;
use tc::config::Config;

pub mod firebat;
pub mod wisp;
pub mod wisp_look;
pub mod zombies;

/// Whether no water or lava touches the box (its low corner, then its high one). False where a block cannot be read.
pub fn is_dry(host: &dyn Host, level: LevelRef, room: [f64; 6]) -> bool {
    let [x0, y0, z0, x1, y1, z1] = room.map(|c| c.floor() as i32);
    let dry = |pos| {
        let id = level.block(host, pos).map(|block| block.id(host));
        id.is_some_and(|id| !["minecraft:water", "minecraft:lava"].contains(&id.as_str()))
    };
    (x0..=x1).all(|x| (y0..=y1).all(|y| (z0..=z1).all(|z| dry([x, y, z]))))
}

/// `potential_spawns`: takes out the mobs the config switches off, which the biome modifiers always add.
pub fn potential_spawns(host: &dyn Host, event: &mut PotentialSpawnsEvent<'_>) {
    keep_switched_on(event.entries, config::current(host.config_files()));
}

fn keep_switched_on(entries: &mut Vec<SpawnEntry>, config: &Config) {
    entries.retain(|entry| config.spawns_naturally(&entry.entity));
}

/// Registers every mob of the mod.
pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    zombies::register(r, ctx);
    wisp::register(r, ctx);
    wisp_look::register(r);
    firebat::register(r, ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mob_switched_off_leaves_the_spawn_list() {
        let left = |config: &Config| -> Vec<String> {
            let entry = |entity: &str| SpawnEntry {
                entity: entity.into(),
                weight: 6,
                min: 1,
                max: 1,
                constant: true,
            };
            let mut entries =
                Vec::from(["minecraft:zombie", zombies::ANGRY, firebat::FIREBAT].map(entry));
            keep_switched_on(&mut entries, config);
            entries.into_iter().map(|entry| entry.entity).collect()
        };
        let mut config = Config::default();
        assert_eq!(left(&config).len(), 3);
        config.spawn_angry_zombies = false;
        assert_eq!(left(&config), ["minecraft:zombie", firebat::FIREBAT]);
        config.spawn_fire_bats = false;
        assert_eq!(left(&config), ["minecraft:zombie"]);
    }
}
