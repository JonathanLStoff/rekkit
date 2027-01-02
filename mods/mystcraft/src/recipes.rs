use crate::config::Config;

pub const TOGGLED: [&str; 7] = [
    "linkbook",
    "notebook",
    "receptacle",
    "lectern",
    "bookstand",
    "desk",
    "binder",
];

pub fn enabled(config: &Config, name: &str) -> bool {
    let crafting = &config.crafting;
    match name {
        "linkbook" => crafting.linkbook,
        "notebook" => crafting.notebook,
        "receptacle" => crafting.receptacle,
        "lectern" => crafting.lectern,
        "bookstand" => crafting.bookstand,
        "desk" => crafting.desk,
        "binder" => crafting.binder,
        _ => true,
    }
}
