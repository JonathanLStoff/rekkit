//! Glue for the golem animation cores: the grey line under the name that tells the five apart.

use crate::glue::tooltip::GREY;
use mod_api::*;
use tc::golems::state::Core;
use tc::items::golem_items::{core_item_name, core_tooltip};

pub fn register(r: &mut dyn Registrar) {
    for core in Core::ALL {
        let item = r.item_key(&format!("thaumrust_3:{}", core_item_name(core)));
        r.item_part(item, GolemCore(core));
    }
}

struct GolemCore(Core);

#[mod_api::horizon_part]
impl ItemPart for GolemCore {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push(tooltip_line(self.0));
    }
}

/// The line and its colour.
fn tooltip_line(core: Core) -> (Text, u32) {
    (Text::literal(core_tooltip(core)), GREY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_core_has_its_grey_line_and_no_lore_that_would_repeat_it() {
        let lines = ["Basic", "Speed", "Intelligence", "Perception", "Strength"];
        assert_eq!(Core::ALL.len(), lines.len());
        for (core, line) in Core::ALL.into_iter().zip(lines) {
            assert_eq!(tooltip_line(core), (Text::literal(line), GREY));
            let file = format!(
                "{}/../content/data/thaumrust_3/horizon/item/{}.json",
                env!("CARGO_MANIFEST_DIR"),
                core_item_name(core)
            );
            let item = std::fs::read_to_string(file).unwrap();
            assert!(!item.contains("minecraft:lore"), "{core:?}");
        }
    }
}
