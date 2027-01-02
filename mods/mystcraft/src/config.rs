#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub instability: bool,
    pub render_labels: bool,
    pub difficulty: String,
    pub provider_id: i32,
    pub crafting: Crafting,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crafting {
    pub linkbook: bool,
    pub notebook: bool,
    pub receptacle: bool,
    pub lectern: bool,
    pub bookstand: bool,
    pub desk: bool,
    pub binder: bool,
}

impl Default for Crafting {
    fn default() -> Self {
        Self {
            linkbook: true,
            notebook: true,
            receptacle: true,
            lectern: true,
            bookstand: true,
            desk: true,
            binder: true,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            instability: true,
            render_labels: false,
            difficulty: String::new(),
            provider_id: 5,
            crafting: Crafting::default(),
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "options.instability" => set_bool(&mut config.instability, value),
                "options.renderlabels" => set_bool(&mut config.render_labels, value),
                "options.difficultyoverride" => {
                    config.difficulty = value.trim_matches('"').to_owned();
                }
                "options.providerId" => {
                    if let Ok(id) = value.parse() {
                        config.provider_id = id;
                    }
                }
                "options.crafting.linkbook.enabled" => {
                    set_bool(&mut config.crafting.linkbook, value)
                }
                "options.crafting.notebook.enabled" => {
                    set_bool(&mut config.crafting.notebook, value)
                }
                "options.crafting.receptacle.enabled" => {
                    set_bool(&mut config.crafting.receptacle, value)
                }
                "options.crafting.lectern.enabled" => set_bool(&mut config.crafting.lectern, value),
                "options.crafting.bookstand.enabled" => {
                    set_bool(&mut config.crafting.bookstand, value)
                }
                "options.crafting.desk.enabled" => set_bool(&mut config.crafting.desk, value),
                "options.crafting.binder.enabled" => set_bool(&mut config.crafting.binder, value),
                _ => {}
            }
        }
        config
    }
}

pub fn default_text() -> String {
    let mut text = String::new();
    text += "options.instability = true\n";
    text += "options.renderlabels = false\n";
    text += "options.difficultyoverride = \"\"\n";
    text += "options.providerId = 5\n";
    for name in [
        "linkbook",
        "notebook",
        "receptacle",
        "lectern",
        "bookstand",
        "desk",
        "binder",
    ] {
        text += &format!("options.crafting.{name}.enabled = true\n");
    }
    text
}

fn set_bool(slot: &mut bool, value: &str) {
    match value {
        "true" => *slot = true,
        "false" => *slot = false,
        _ => {}
    }
}
