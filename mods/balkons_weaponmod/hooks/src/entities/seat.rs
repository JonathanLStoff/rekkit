use mod_api::*;

pub fn register(_: &mut dyn Registrar) {}

pub fn rider(_host: &dyn ServerHost, _cannon: EntityRef) -> Option<EntityRef> {
    None
}

pub fn sit(_host: &mut dyn ServerHost, _cannon: EntityRef, _player: PlayerRef) -> bool {
    false
}

pub fn throw_off(_host: &mut dyn ServerHost, _cannon: EntityRef) {}
