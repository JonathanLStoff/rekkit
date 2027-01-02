use super::agebook;
use crate::book_screen;
use crate::entities::linkbook_entity::{drop_book, drop_stack};
use crate::travel;
use ex::linking::options::LinkOptions;
use ex::linking::permissions::{self, Kind, Refusal, Traveller};
use ex::linking::teleport::leaves_entity;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::BTreeSet;
use std::sync::Mutex;

pub const LINK: &str = "mystcraft_link";
pub const AGE: &str = "mystcraft_age";
pub const PAGES: &str = "mystcraft_pages";

const OP_LEVEL: u8 = 2;

static IN_TRANSIT: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());

fn text(stack: &ItemStack, key: &str) -> Option<String> {
    bridge::custom_data(stack).remove(key)
}

fn put(stack: &mut ItemStack, key: &str, value: String) {
    let mut data = bridge::custom_data(stack);
    data.insert(key.to_owned(), value);
    bridge::set_custom_data(stack, &data, None);
}

pub fn read_link(stack: &ItemStack) -> Option<LinkOptions> {
    ::serde_json::from_str(&text(stack, LINK)?).ok()
}

pub fn set_link(stack: &mut ItemStack, link: &LinkOptions) {
    if let Ok(value) = ::serde_json::to_string(link) {
        put(stack, LINK, value);
    }
}

pub fn read_age(stack: &ItemStack) -> Option<usize> {
    ::serde_json::from_str(&text(stack, AGE)?).ok()
}

pub fn set_age(stack: &mut ItemStack, slot: usize) {
    put(stack, AGE, slot.to_string());
}

pub fn read_pages(stack: &ItemStack) -> Vec<String> {
    text(stack, PAGES)
        .and_then(|value| ::serde_json::from_str::<Vec<String>>(&value).ok())
        .unwrap_or_default()
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    if read_age(event.stack).is_some() {
        return;
    }
    let Some(link) = read_link(event.stack) else {
        return;
    };
    event.lines.push((
        Text::translate("tooltip.mystcraft.linkbook", vec![Text::literal(link.name)]),
        0xFFAA_AAAA,
    ));
}

pub fn chat(host: &mut dyn ServerHost, player: u128, line: &str) {
    if let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) {
        game.native_chat(line);
    }
}

fn refusal_text(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Dead | Refusal::Riding => "This book cannot link you right now.",
        Refusal::SameDimension => "This book links only to another dimension.",
        Refusal::Disarmed => "This book is disarmed.",
        Refusal::Depart => "You may not leave this dimension.",
        Refusal::Entry => "You may not enter that dimension.",
    }
}

fn block_at(game: &Game<'_>) -> [i32; 3] {
    game.feet()
        .map_or([0; 3], |feet| feet.map(|v| v.floor() as i32))
}

pub fn edit_held(
    host: &mut dyn ServerHost,
    player: u128,
    held: &ItemStack,
    edit: impl FnOnce(&mut ItemStack),
) -> bool {
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, Some(held))) else {
        return false;
    };
    let whole = game.stack(held);
    let Some(mut item) = game.engine(&whole) else {
        return false;
    };
    edit(&mut item);
    let done = game.stack(&item);
    if whole.count > 1 {
        let mut rest = whole.clone();
        rest.count -= 1;
        let at = block_at(&game);
        game.set_held(&rest);
        game.pop_resource(at, done);
    } else {
        game.set_held(&done);
    }
    true
}

fn spend_held(host: &mut dyn ServerHost, player: u128, held: &ItemStack, following: bool) {
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, Some(held))) else {
        return;
    };
    if game.is_creative() {
        return;
    }
    let whole: Stack = game.stack(held);
    let mut used = whole.clone();
    used.count = 1;
    let mut left = whole;
    left.count = left.count.saturating_sub(1);
    game.set_held(&left);
    let spent = game.engine(&used);
    drop(game);
    let (Some(item), Some(holder)) = (spent, host.player(player)) else {
        return;
    };
    if leaves_entity(following) {
        drop_book(host, holder, item);
    } else {
        drop_stack(host, holder, item);
    }
}

fn transit(host: &mut dyn ServerHost, player: u128, book: &ItemStack) -> bool {
    let Ok(mut moving) = IN_TRANSIT.lock() else {
        log::warn!("mystcraft: book travel refused: the transit lock is poisoned");
        return false;
    };
    if !moving.insert(player) {
        log::warn!("mystcraft: book travel refused: player {player} is already in transit");
        return false;
    }
    drop(moving);
    let moved = move_book(host, player, book);
    if let Ok(mut moving) = IN_TRANSIT.lock() {
        moving.remove(&player);
    }
    moved
}

fn move_book(host: &mut dyn ServerHost, player: u128, book: &ItemStack) -> bool {
    let Some(link) = read_link(book) else {
        log::warn!("mystcraft: book travel refused: the book has no link (unlinked)");
        return false;
    };
    let from = host.dimension().to_string();
    let Some(level) = host.level(host.dimension()) else {
        log::warn!("mystcraft: book travel refused: the player's dimension {from} is not loaded");
        return false;
    };
    let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(player)) else {
        log::warn!("mystcraft: book travel refused: player {player} is not an entity in {from}");
        return false;
    };
    let op = host
        .operator_level(player)
        .is_some_and(|level| level >= OP_LEVEL);
    let who = Traveller {
        kind: Kind::Player,
        alive: entity.is_alive(&*host) != Some(false),
        riding: entity.is_passenger(&*host) == Some(true),
        op,
    };
    if let Err(refusal) = permissions::check(who, &from, &link, &link.lists) {
        log::warn!(
            "mystcraft: book travel refused by the permission check: {refusal:?} (from {from} to {})",
            link.dimension
        );
        chat(host, player, refusal_text(refusal));
        return false;
    }
    let target = travel::Link {
        dimension: link.dimension,
        pos: link.pos,
        yaw: link.yaw,
        maintain_momentum: link.maintain_momentum,
        generate_platform: link.generate_platform,
        to_spawn: link.age.is_some(),
    };
    let flags = travel::Flags {
        disarm: link.disarm,
        following: false,
        intra: link.intra_linking,
    };
    travel::move_with(host, entity, &target, flags, None)
}

pub fn here(host: &mut dyn ServerHost, player: u128) -> Option<LinkOptions> {
    let dimension = host.dimension().to_string();
    let game = Game::new(host)?.with_player(player, None);
    Some(LinkOptions {
        dimension,
        pos: game.feet()?,
        yaw: game.look()?[0],
        ..LinkOptions::default()
    })
}

pub fn write_slot(host: &mut dyn ServerHost, player: u128, slot: i32, item: &ItemStack) {
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, None)) else {
        return;
    };
    let held = game.stack(item);
    game.set_slot(slot, Some(&held));
}

pub fn initialize(
    host: &mut dyn ServerHost,
    event: &mut UseItemEvent<'_>,
) -> Option<InteractionResult> {
    let link = here(host, event.player)?;
    edit_held(host, event.player, event.stack, |item| {
        set_link(item, &link)
    });
    Some(InteractionResult::Success)
}

pub fn travel_held(
    host: &mut dyn ServerHost,
    player: u128,
    held: &ItemStack,
) -> Option<InteractionResult> {
    if !transit(host, player, held) {
        return None;
    }
    spend_held(host, player, held, false);
    Some(InteractionResult::Success)
}

pub fn travel_from(
    host: &mut dyn ServerHost,
    player: u128,
    book: &ItemStack,
) -> Option<InteractionResult> {
    transit(host, player, book).then_some(InteractionResult::Success)
}

pub struct Use {
    pub age: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Use {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if !matches!(event.hand, Hand::Main) {
            return None;
        }
        self.open(host, event)
    }
}

impl Use {
    fn open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if self.age && !agebook::bound(event.stack) {
            let title = agebook::bind(host, event)?;
            return book_screen::open(host, event.player, book_screen::MENU, &title)
                .map(|_| InteractionResult::Success);
        }
        let Some(link) = read_link(event.stack) else {
            return initialize(host, event);
        };
        book_screen::open(host, event.player, book_screen::MENU, &link.name)
            .map(|_| InteractionResult::Success)
    }
}

pub struct Tick {
    pub age: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Tick {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if self.age {
            agebook::tick(host, event);
            return;
        }
        if read_link(event.stack).is_some() {
            return;
        }
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(link) = here(host, player) else {
            return;
        };
        let mut item = event.stack.clone();
        set_link(&mut item, &link);
        write_slot(host, player, event.slot, &item);
    }
}

pub fn register(r: &mut dyn Registrar, id: &str, age: bool) {
    let item = r.item_key(id);
    r.item_part(item, Use { age });
    r.item_part(item, Tick { age });
}
