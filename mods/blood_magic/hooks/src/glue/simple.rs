use blood_magic::spell::paradigm::{Caster, look_vector};
use blood_magic::spell::simple::{
    Throw, earth_bender, explosions, fire_burst, frozen_water, holy_blast, lightning_bolt,
    teleport, watery_grave, wind_gust,
};
use blood_magic::spell::table::{self, Mode, Simple};
use blood_magic::world::{Budget, Owner, Pos, World};
use mod_api::*;
use rekkit_hooks::Game;

use super::{acts, network, projectile, spell};

const NAMESPACE: &str = "blood_magic:";
const ALTAR: &str = "blood_magic:blood_altar";

const SPEED: f64 = 1.2;
const INACCURACY: f64 = 1.0;

#[derive(Clone, Copy)]
enum Rule {
    Acts(fn(&Caster, &mut World<'_>)),
    Throws(fn(&Caster, &mut World<'_>) -> Vec<Throw>),
}

fn spell_at(game: &mut Game<'_>, heart: Pos) -> Option<Simple> {
    let [x, y, z] = heart;
    [[x - 1, y, z], [x + 1, y, z], [x, y, z - 1], [x, y, z + 1]]
        .into_iter()
        .find_map(|pos| {
            spell::load(game, pos);
            if game.native_block(pos) != ALTAR {
                return None;
            }
            let stack = game.item_slot(pos, 0)?;
            table::spell_for_item(&game.item_id(stack.item()))
        })
}

fn paradigm_above(game: &Game<'_>, heart: Pos) -> Option<Mode> {
    let [x, y, z] = heart;
    table::mode_for_skull(&game.native_block([x, y + 1, z]))
}

fn rule(spell: Simple, mode: Mode) -> Rule {
    use Mode::*;
    use Rule::{Acts, Throws};
    use Simple::*;
    match (spell, mode) {
        (FireBurst, Ranged) => Throws(fire_burst::offensive_ranged),
        (FireBurst, Melee) => Throws(fire_burst::offensive_melee),
        (FireBurst, Defensive) => Acts(fire_burst::defensive),
        (FireBurst, Environmental) => Acts(fire_burst::environmental),
        (FrozenWater, Ranged) => Throws(frozen_water::offensive_ranged),
        (FrozenWater, Melee) => Throws(frozen_water::offensive_melee),
        (FrozenWater, Defensive) => Acts(frozen_water::defensive),
        (FrozenWater, Environmental) => Acts(frozen_water::environmental),
        (WindGust, Ranged) => Throws(wind_gust::offensive_ranged),
        (WindGust, Melee) => Acts(wind_gust::offensive_melee),
        (WindGust, Defensive) => Acts(wind_gust::defensive),
        (WindGust, Environmental) => Acts(wind_gust::environmental),
        (LightningBolt, Ranged) => Throws(lightning_bolt::offensive_ranged),
        (LightningBolt, Melee) => Acts(lightning_bolt::offensive_melee),
        (LightningBolt, Defensive) => Acts(lightning_bolt::defensive),
        (LightningBolt, Environmental) => Throws(lightning_bolt::environmental),
        (HolyBlast, Ranged) => Throws(holy_blast::offensive_ranged),
        (HolyBlast, Melee) => Acts(holy_blast::offensive_melee),
        (HolyBlast, Defensive) => Throws(holy_blast::defensive),
        (HolyBlast, Environmental) => Acts(holy_blast::environmental),
        (EarthBender, Ranged) => Throws(earth_bender::offensive_ranged),
        (EarthBender, Melee) => Throws(earth_bender::offensive_melee),
        (EarthBender, Defensive) => Acts(earth_bender::defensive),
        (EarthBender, Environmental) => Acts(earth_bender::environmental),
        (Explosions, Ranged) => Throws(explosions::offensive_ranged),
        (Explosions, Melee) => Acts(explosions::offensive_melee),
        (Explosions, Defensive) => Acts(explosions::defensive),
        (Explosions, Environmental) => Acts(explosions::environmental),
        (Teleport, Ranged) => Throws(teleport::offensive_ranged),
        (Teleport, Melee) => Throws(teleport::offensive_melee),
        (Teleport, Defensive) => Acts(teleport::defensive),
        (Teleport, Environmental) => Acts(teleport::environmental),
        (WateryGrave, Ranged) => Throws(watery_grave::offensive_ranged),
        (WateryGrave, Melee) => Throws(watery_grave::offensive_melee),
        (WateryGrave, Defensive) => Acts(watery_grave::defensive),
        (WateryGrave, Environmental) => Acts(watery_grave::environmental),
    }
}

fn run(game: &mut Game<'_>, rule: Rule) {
    let Some(player) = game.player() else {
        return;
    };
    let Some(who) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let (Some(at), Some([yaw, pitch])) = (game.feet(), game.look()) else {
        return;
    };
    let caster = Caster {
        body: who.id(),
        at,
        look: look_vector(yaw, pitch),
    };
    let tick = game.game_time() as u64;
    let (throws, effects) = {
        let mut view = acts::view(&mut *game.host, game.level);
        let mut budget = Budget::default();
        let mut world = World::new(&mut view, &mut budget, tick);
        let throws = match rule {
            Rule::Acts(act) => {
                act(&caster, &mut world);
                Vec::new()
            }
            Rule::Throws(throw) => throw(&caster, &mut world),
        };
        (throws, world.finish())
    };
    let left = acts::carry_out(&mut *game.host, game.level, effects);
    if !left.is_empty() {
        log::error!(
            "{NAMESPACE}spell table: {} acts were not carried out",
            left.len()
        );
    }
    for throw in throws {
        projectile::throw(
            &mut *game.host,
            game.level,
            throw,
            &caster,
            SPEED,
            INACCURACY,
        );
    }
}

pub(super) fn linked(game: &mut Game<'_>, heart: Pos) -> Option<(Simple, Mode)> {
    Some((spell_at(game, heart)?, paradigm_above(game, heart)?))
}

pub(super) fn cast(game: &mut Game<'_>, owner: Owner, (spell, mode): (Simple, Mode)) -> bool {
    let cost = table::energy(spell, mode) as i32;
    if !network::charge(game, owner, cost) {
        return false;
    }
    run(game, rule(spell, mode));

    network::charge(game, owner, cost)
}
