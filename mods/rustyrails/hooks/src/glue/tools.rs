//! The Trackman's goggles' aura (`ItemGoggles`). The magnifying glass's "placed by" message is not built yet:
//! the hook API has no uuid-to-name lookup for the owner.
//! The aura is kept in the stack's custom data, under "aura".

use super::{cart_kinds, owner};
use mod_api::*;
use rekkit_hooks::{Game, bridge};

const GOGGLES: &str = "rustyrails:goggles";
const GLASS: &str = "rustyrails:magnifying_glass";
const AURAS: [&str; 3] = ["none", "anchor", "tuning"];
/// `0xAAAAAA`, the grey of the item tooltips.
const GREY: u32 = 0x00AA_AAAA;

/// The aura a goggles stack shows (`ItemGoggles.getAura`).
fn current_aura(stack: &ItemStack) -> &'static str {
    let data = bridge::custom_data(stack);
    let held = data.get("aura").map(String::as_str);
    AURAS
        .into_iter()
        .find(|aura| Some(*aura) == held)
        .unwrap_or(AURAS[0])
}

struct Goggles;

#[mod_api::horizon_part]
impl ItemPart for Goggles {
    /// `ItemGoggles.onItemRightClick`: the next aura, named to the player.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let at = AURAS
            .iter()
            .position(|aura| *aura == current_aura(event.stack))?;
        let next = AURAS[(at + 1) % AURAS.len()];
        let mut stack = event.stack.clone();
        let mut data = bridge::custom_data(&stack);
        data.insert("aura".into(), next.into());
        bridge::set_custom_data(&mut stack, &data, None);
        let mut game = Game::new(host)?.with_player(event.player, Some(&stack));
        let held = game.stack(&stack);
        game.set_held(&held);
        let player = host.player(event.player)?;
        let name = Text::translate(format!("gui.rustyrails.goggles.aura.{next}"), Vec::new());
        if let Err(error) = player.tell(
            host,
            Text::translate("gui.rustyrails.goggles.mode", vec![name]),
        ) {
            log::error!("rustyrails:goggles: {error:?}");
        }
        Some(InteractionResult::Success)
    }
}

/// The goggles' lines: the current aura and how to change it (`ItemGoggles.addInformation`). Only goggles keep
/// an aura, so a stack without one gets no lines.
pub fn tooltip(_: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !bridge::custom_data(event.stack).contains_key("aura") {
        return;
    }
    let name = Text::translate(
        format!("gui.rustyrails.goggles.aura.{}", current_aura(event.stack)),
        Vec::new(),
    );
    event.lines.push((
        Text::translate("gui.rustyrails.goggles.mode", vec![name]),
        GREY,
    ));
    event.lines.push((
        Text::translate("gui.rustyrails.goggles.tip", Vec::new()),
        GREY,
    ));
}

/// `gui.rustyrails.mag.glass.placedby`: the thing's name, then its owner's name, said to the player.
fn placed_by(host: &mut dyn ServerHost, player: u128, thing: Text, owner: u128) -> Option<()> {
    let name = host.profile_by_uuid(owner)?.name;
    let player = host.player(player)?;
    let text = Text::translate(
        "gui.rustyrails.mag.glass.placedby",
        vec![thing, Text::literal(name)],
    );
    if let Err(error) = player.tell(host, text) {
        log::error!("rustyrails:magnifying_glass: {error:?}");
    }
    Some(())
}

struct Glass;

#[mod_api::horizon_part]
impl ItemPart for Glass {
    /// `ItemMagnifyingGlass.onItemUseFirst`: a machine we placed, with its placer's name.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let pos = event.pos;
        let level = Game::new(host)?.level;
        let owner = owner::get(host, level, pos)?;
        let block = Game::new(host)?.native_block(pos).replacen(':', ".", 1);
        placed_by(
            host,
            event.player,
            Text::translate(format!("block.{block}"), Vec::new()),
            owner,
        )?;
        Some(InteractionResult::Success)
    }
}

/// `ItemMagnifyingGlass.onEntityInteract`: a cart's item name and its owner, and the click is taken.
pub fn glass_cart(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let held = event.stack?;
    if Game::new(host)?.item_id(held.item()) != GLASS {
        return None;
    }
    let cart = host.entity(event.entity as u32)?;
    let item = cart_kinds::kind(host, cart)?;
    let owner = cart_kinds::held_by(host, cart)?.owner?;
    let player = host.acting_player()?.uuid();
    placed_by(
        host,
        player,
        Text::translate(format!("item.{}", item.replacen(':', ".", 1)), Vec::new()),
        owner,
    )?;
    Some(InteractionResult::Success)
}

pub fn register(r: &mut dyn Registrar) {
    let glass = r.item_key(GLASS);
    r.item_part(glass, Glass);
    let goggles = r.item_key(GOGGLES);
    r.item_part(goggles, Goggles);
}
