pub mod blast;
pub(crate) mod camouflage;
pub(crate) mod contraption;
pub(crate) mod designators;
mod detector;
pub(crate) mod disrupter;
pub(crate) mod effects;
mod emp;
pub(crate) mod explosive;
pub(crate) mod field;
mod filler;
mod flying_block;
mod fragment;
pub(crate) mod grenade;
mod handheld;
pub(crate) mod launcher;
pub(crate) mod machine;
pub(crate) mod minecart;
mod missile;
pub mod movers;
pub(crate) mod protection;
pub(crate) mod radar;
mod registry;
mod sentry;
pub(crate) mod tracker;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    registry::register(r);
    explosive::register(r);
    rekkit_hooks::lit::register(
        r,
        "rustbm:lit",
        rustbm::explosive::Kind::ALL.map(explosive::block_id),
    );
    blast::register(r);
    fragment::register(r);
    movers::register(r);
    grenade::register(r);
    handheld::register(r);
    effects::register(r);
    missile::register(r);
    minecart::register(r);
    launcher::register(r);
    radar::register(r);
    emp::register(r);
    contraption::register(r);
    camouflage::register(r);
    detector::register(r);
    disrupter::register(r);
    designators::register(r);
    filler::register(r);
    sentry::register(r);
    tracker::register(r);
}
