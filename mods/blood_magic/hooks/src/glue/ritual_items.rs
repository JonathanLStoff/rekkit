use blood_magic::ritual::RITUAL_STONE;
use blood_magic::ritual::RuneKind;
use blood_magic::ritual::items;
use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::seen;

use super::{alchemy, network};

const CRYSTALS: [&str; 3] = [
    "blood_magic:weak_activation_crystal",
    "blood_magic:awakened_activation_crystal",
    "blood_magic:creative_activation_crystal",
];

const GREY: u32 = 0xFFAA_AAAA;
const BLUE: u32 = 0xFFFF_5555;

pub(super) fn crystal_meta(id: &str) -> Option<u8> {
    (0..).zip(CRYSTALS).find(|(_, c)| *c == id).map(|(m, _)| m)
}

pub(super) struct Crystal;

#[mod_api::horizon_part]
impl ItemPart for Crystal {

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if network::owner_of(event.stack).is_some() {
            return None;
        }
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut crystal = event.stack.clone();
        let item = game.item_id(crystal.item());
        if network::bind(&mut crystal, &item, Owner(event.player), &name, true) {
            let held = game.stack(&crystal);
            game.set_held(&held);
        }
        None
    }
}

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = seen(host, event.stack).item;
    if items::rune_of(&id).is_some() {
        let about = Text::literal("The writing is on the wall...");
        event.lines.push((about, GREY));
        if let Some(binding) = network::owner_of(event.stack) {
            let owner = Text::literal(format!("Current Owner: {}", binding.name));
            event.lines.push((owner, GREY));
        }
        return;
    }
    let Some(meta) = crystal_meta(&id) else {
        return;
    };
    let mut line = |text: Text, colour: u32| event.lines.push((text, colour));
    let about = match meta {
        0 => "Activates low-level rituals",
        1 => "Activates more powerful rituals",
        _ => "Creative Only - activates any ritual",
    };
    line(Text::literal(about), GREY);
    if meta == 1 {
        let shift = ["left", "right"]
            .iter()
            .any(|s| host.is_key_down(&format!("key.keyboard.{s}.shift")));
        if !shift {
            line(Text::literal("-Press shift for Recipe-"), GREY);
        } else if let Some(recipe) = alchemy::table().iter().find(|r| r.output.item_id == id) {
            line(Text::literal("Recipe:"), BLUE);
            for input in recipe.inputs.iter().flatten() {
                let key = format!("item.{}", input.item_id.replace(':', "."));
                line(Text::translate(key, Vec::new()), GREY);
            }
        }
    }
    if let Some(binding) = network::owner_of(event.stack) {
        line(
            Text::literal(format!("Current Owner: {}", binding.name)),
            GREY,
        );
    }
}

struct Scribe(RuneKind);

#[mod_api::horizon_part]
impl ItemPart for Scribe {

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));

        if game.answered() {
            return None;
        }
        let mut tool = event.stack.clone();
        let item = game.item_id(tool.item());
        if !network::bind(&mut tool, &item, Owner(event.player), &name, true) {
            return None;
        }
        tool.set_damage(items::after_air(tool.damage()));
        let held = game.stack(&tool);
        game.set_held(&held);
        None
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let max = host.max_damage(event.stack.item()).unwrap_or(0);
        if items::worn_out(event.stack.damage(), max) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));

        if game.native_block(event.pos) != RITUAL_STONE || game.is_sneaking() {
            return None;
        }

        game.native_set_block_property(event.pos, "rune", self.0.state_name());
        if !game.is_creative() {
            let mut tool = event.stack.clone();
            tool.set_damage(items::after_write(tool.damage()));
            let held = game.stack(&tool);
            game.set_held(&held);
        }
        game.answer()
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (id, kind) in items::TOOLS {
        let key = r.item_key(id);
        r.item_part(key, Scribe(kind));
    }
    for id in CRYSTALS {
        let key = r.item_key(id);
        r.item_part(key, Crystal);
    }
}
