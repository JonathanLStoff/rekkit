use rekkit_hooks::Game;
use tc::golem::{Amount, Golem, Jar};
use tc::trees::Pos;

use crate::essentia::{UP, Vessel, add, take, vessel};

pub(super) const JAR_CAP: i32 = 250;
pub(super) const ALEMBIC_CAP: i32 = 32;

pub(super) fn read(game: &mut Game<'_>, pos: Pos) -> Option<Jar> {
    let (aspect, amount, cap) = vessel(&mut *game.host, pos, UP, |v| match v {
        Vessel::Jar(j) => Some((j.aspect.clone(), j.amount, JAR_CAP)),
        Vessel::Alembic(a) => Some((a.aspect.clone(), a.amount, ALEMBIC_CAP)),
        _ => None,
    })??;
    Some(Jar {
        pos,
        aspect,
        amount,
        cap,
    })
}

pub(super) fn put(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let Some(held) = golem.essentia.clone() else {
        return;
    };
    let left = add(&mut *game.host, at, UP, &held.id, held.amount);
    golem.essentia = (left > 0).then_some(Amount {
        amount: left,
        ..held
    });
}

pub(super) fn gather(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let Some(jar) = read(game, at) else {
        return;
    };
    let Some(aspect) = jar.aspect else {
        return;
    };
    let held = golem.essentia.clone();
    if held.as_ref().is_some_and(|h| h.id != aspect) {
        return;
    }
    let have = held.as_ref().map_or(0, |h| h.amount);
    let room = golem.carry_limit() - have;
    if room <= 0 {
        return;
    }
    let got = take(&mut *game.host, at, UP, &aspect, room.min(jar.amount));
    if got > 0 {
        golem.essentia = Some(Amount {
            id: aspect,
            amount: have + got,
        });
    }
}
