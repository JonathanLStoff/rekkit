//! The names the info book has a page about: the original's blocks and items that carry
//! `@BookDocumentation`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Block,
    Item,
}

/// A block or item with a page in the book. `video` is the name its video has at the original's site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Documented {
    pub kind: Kind,
    pub name: &'static str,
    video: Option<&'static str>,
}

const fn block(name: &'static str) -> Documented {
    entry(Kind::Block, name, None)
}

const fn item(name: &'static str) -> Documented {
    entry(Kind::Item, name, None)
}

/// One with a video, of the same name.
const fn filmed(kind: Kind, name: &'static str) -> Documented {
    entry(kind, name, Some(name))
}

const fn entry(kind: Kind, name: &'static str, video: Option<&'static str>) -> Documented {
    Documented { kind, name, video }
}

/// Every one of the mod, whether this build has it or not.
pub const DOCUMENTED: [Documented; 42] = [
    block("autoanvil"),
    block("autoenchantmenttable"),
    block("bear_trap"),
    block("bigbutton"),
    block("blockbreaker"),
    block("block_placer"),
    filmed(Kind::Block, "builder_guide"),
    filmed(Kind::Block, "canvas"),
    filmed(Kind::Block, "drawingtable"),
    filmed(Kind::Block, "elevator"),
    block("fan"),
    filmed(Kind::Block, "guide"),
    block("item_dropper"),
    filmed(Kind::Block, "ladder"),
    filmed(Kind::Block, "paintmixer"),
    block("path"),
    block("ropeladder"),
    block("scaffolding"),
    block("sky"),
    block("sponge"),
    block("sprinkler"),
    filmed(Kind::Block, "tank"),
    block("vacuumhopper"),
    block("village_highlighter"),
    block("xpbottler"),
    block("xpdrain"),
    block("xpshower"),
    filmed(Kind::Item, "crane_backpack"),
    filmed(Kind::Item, "crane_control"),
    filmed(Kind::Item, "cursor"),
    item("devnull"),
    item("epic_eraser"),
    filmed(Kind::Item, "hangglider"),
    filmed(Kind::Item, "luggage"),
    entry(Kind::Item, "paint_brush", Some("paintbrush")),
    item("sleeping_bag"),
    item("slimalyzer"),
    item("sonicglasses"),
    item("spongeonastick"),
    filmed(Kind::Item, "squeegee"),
    item("unprepared_stencil"),
    item("wrench"),
];

impl Documented {
    pub fn id(&self) -> String {
        format!("openblocks:{}", self.name)
    }

    /// The sprite of an item's picture.
    pub fn sprite(&self) -> String {
        let file = match self.name {
            "crane_control" => "manipulator_idle",
            "paint_brush" => "paintbrush",
            "sleeping_bag" => "sleepingbag",
            "slimalyzer" => "slimeoff",
            name => name,
        };
        format!("openblocks:item/{file}")
    }

    /// The lang key of its name, which is its page's title.
    pub fn title(&self) -> String {
        let kind = match self.kind {
            Kind::Block => "block",
            Kind::Item => "item",
        };
        format!("{kind}.openblocks.{}", self.name)
    }

    pub fn description(&self) -> String {
        format!("{}.description", self.title())
    }

    /// Where its video is.
    pub fn video(&self) -> Option<String> {
        let kind = match self.kind {
            Kind::Block => "tile",
            Kind::Item => "item",
        };
        self.video
            .map(|name| format!("{VIDEOS}/tutorial.openblocks.{kind}.{name}"))
    }
}

/// The game tells a mod no language, so every link is the English one.
const VIDEOS: &str = "https://videos.openmods.info/en_US";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_its_texts() {
        let texts = include_str!("../../content/assets/openblocks/lang/en_us.json");
        for one in DOCUMENTED {
            for key in [one.title(), one.description()] {
                assert!(texts.contains(&format!("\"{key}\":")), "{key}");
            }
        }
    }

    #[test]
    fn every_item_has_its_picture() {
        let items = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/content/assets/openblocks/textures/item"
        );
        for one in DOCUMENTED.iter().filter(|one| one.kind == Kind::Item) {
            let file = one.sprite().replace("openblocks:item/", "");
            let path = std::path::Path::new(items).join(file + ".png");
            assert!(path.is_file(), "{}", path.display());
        }
    }

    #[test]
    fn a_name_stands_once() {
        let mut ids: Vec<_> = DOCUMENTED.iter().map(Documented::id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), DOCUMENTED.len());
    }

    #[test]
    fn videos_keep_their_first_names() {
        let video = |name| {
            let one = DOCUMENTED.iter().find(|one| one.name == name);
            one.and_then(Documented::video)
        };
        let brush = "https://videos.openmods.info/en_US/tutorial.openblocks.item.paintbrush";
        assert_eq!(video("paint_brush").as_deref(), Some(brush));
        let tank = "https://videos.openmods.info/en_US/tutorial.openblocks.tile.tank";
        assert_eq!(video("tank").as_deref(), Some(tank));
        assert_eq!(video("fan"), None);
    }
}
