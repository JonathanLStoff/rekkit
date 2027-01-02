pub mod around;
pub mod computers;
pub mod drive;
pub mod monitor;
pub mod net;
pub mod printer;
pub mod printout;
pub mod recipes;
pub mod screen;
pub mod turtle;
mod turtle_acts;

use mod_api::Registrar;

pub fn register(r: &mut dyn Registrar) {
    computers::register(r);
    around::register(r);
    drive::register(r);
    monitor::register(r);
    printer::register(r);
    printout::register(r);
    recipes::register(r);
    turtle::register(r);
    net::register(r);
}
