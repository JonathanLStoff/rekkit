use crate::station;
use mod_api::*;
use mrfs::access::{Card, Member, Player, Right, Rights, SecurityStation, allowed};
use rekkit_hooks::bridge;
use rekkit_hooks::{Game, machine};
use std::collections::HashMap;

pub const KIND: &str = "mffs_card";
pub const OWNER: &str = "mffs_owner";
const NAME: &str = "mffs_name";
const RIGHTS: &str = "mffs_rights";
const LINK: &str = "mffs_link";
pub const VALIDITY: &str = "mffs_validity";

fn bits(rights: Rights) -> u32 {
    Right::ALL
        .iter()
        .enumerate()
        .filter(|(_, right)| rights.contains(**right))
        .fold(0, |sum, (index, _)| sum | (1 << index))
}

fn rights_of(bits: u32) -> Rights {
    Right::ALL
        .iter()
        .enumerate()
        .filter(|(index, _)| bits & (1 << index) != 0)
        .fold(Rights::default(), |rights, (_, right)| rights.with(*right))
}

fn number<T: std::str::FromStr>(data: &HashMap<String, String>, key: &str) -> Option<T> {
    data.get(key)?.parse().ok()
}

pub fn card(stack: &ItemStack) -> Option<Card> {
    let data = bridge::custom_data(stack);
    let rights = rights_of(number(&data, RIGHTS)?);
    match data.get(KIND)?.as_str() {
        "blank" => Some(Card::Blank),
        "id" => Some(Card::PersonalId {
            owner: number(&data, OWNER)?,
            name: data.get(NAME).cloned().unwrap_or_default(),
            rights,
        }),
        "access" => Some(Card::Access {
            link_id: number(&data, LINK)?,
            validity: number(&data, VALIDITY)?,
            rights,
        }),
        "link" => Some(Card::SecurityLink {
            station_id: number(&data, LINK)?,
        }),
        _ => None,
    }
}

pub fn write(stack: &mut ItemStack, card: &Card) {
    let mut entries = HashMap::new();
    let mut name = None;
    match card {
        Card::Blank => {
            entries.insert(KIND.to_owned(), "blank".to_owned());
        }
        Card::PersonalId {
            owner,
            name: holder,
            rights,
        } => {
            entries.insert(KIND.to_owned(), "id".to_owned());
            entries.insert(OWNER.to_owned(), owner.to_string());
            entries.insert(NAME.to_owned(), holder.clone());
            entries.insert(RIGHTS.to_owned(), bits(*rights).to_string());
            name = Some(holder.as_str());
        }
        Card::Access {
            link_id,
            validity,
            rights,
        } => {
            entries.insert(KIND.to_owned(), "access".to_owned());
            entries.insert(LINK.to_owned(), link_id.to_string());
            entries.insert(VALIDITY.to_owned(), validity.to_string());
            entries.insert(RIGHTS.to_owned(), bits(*rights).to_string());
        }
        Card::SecurityLink { station_id } => {
            entries.insert(KIND.to_owned(), "link".to_owned());
            entries.insert(LINK.to_owned(), station_id.to_string());
            entries.insert(RIGHTS.to_owned(), "0".to_owned());
        }
    }
    bridge::set_custom_data(stack, &entries, name);
}

pub fn personal_owner(slots: &[Option<ItemStack>]) -> Option<u128> {
    match slots.first()?.as_ref().and_then(card)? {
        Card::PersonalId { owner, .. } => Some(owner),
        _ => None,
    }
}

pub fn owner_of(game: &mut Game, pos: [i32; 3]) -> Option<u128> {
    let stored = game
        .native_with_mod_block_entity(pos, |entity| {
            machine::get::<String>(&entity.nbt, OWNER).and_then(|text| text.parse().ok())
        })
        .flatten();
    if stored.is_some() {
        return stored;
    }
    let holder = personal_owner(&game.item_slots(pos))?;
    let _ = game.native_with_mod_block_entity(pos, |entity| {
        machine::put(&mut entity.nbt, OWNER, &holder.to_string())
    });
    Some(holder)
}

fn cards_in(stacks: &[Option<ItemStack>]) -> Vec<Card> {
    stacks.iter().flatten().filter_map(card).collect()
}

pub fn full() -> Rights {
    Right::ALL
        .iter()
        .fold(Rights::default(), |rights, right| rights.with(*right))
}

fn members_of(cards: &[Card]) -> Vec<Member> {
    cards
        .iter()
        .filter_map(|card| match card {
            Card::PersonalId {
                owner,
                name,
                rights,
            } => Some(Member {
                uuid: *owner,
                name: name.clone(),
                rights: *rights,
            }),
            _ => None,
        })
        .collect()
}

pub fn linked(game: &Game, pos: [i32; 3]) -> Option<u64> {
    linked_in(&game.item_slots(pos))
}

pub fn linked_in(slots: &[Option<ItemStack>]) -> Option<u64> {
    slots.iter().flatten().find_map(|stack| match card(stack) {
        Some(Card::SecurityLink { station_id }) => Some(station_id),
        _ => None,
    })
}

pub fn opens(game: &mut Game, pos: [i32; 3], player: u128, right: Right) -> bool {
    let link = linked(game, pos);
    link.is_none_or(|station_id| {
        i32::try_from(station_id).is_ok_and(|station| may(game, station, player, right))
    })
}

pub fn refuse(game: &mut Game, open: bool) -> Option<InteractionResult> {
    if open {
        return None;
    }
    game.native_chat("[Field Security] Fail: access denied");
    Some(InteractionResult::Fail)
}

pub fn may(game: &mut Game, station: i32, player: u128, right: Right) -> bool {
    let Some(pos) = station::find(game, station) else {
        return false;
    };
    may_at(game, pos, station, player, right)
}

pub fn may_at(game: &mut Game, pos: [i32; 3], station: i32, player: u128, right: Right) -> bool {
    if !game.is_loaded(pos) {
        return false;
    }
    let owner = owner_of(game, pos);
    let station_cards = cards_in(&game.item_slots(pos));
    let found = game.host.player(player);
    let name = found
        .as_ref()
        .and_then(|found| found.name(&*game.host))
        .unwrap_or_default();
    let held = found
        .and_then(|found| found.inventory_slots(&*game.host))
        .map(|slots| cards_in(&slots.into_iter().map(|(_, s)| Some(s)).collect::<Vec<_>>()))
        .unwrap_or_default();
    let state = SecurityStation {
        id: station as u64,
        active: owner.is_some(),
        owner: owner.map(|uuid| Member {
            uuid,
            name: String::new(),
            rights: full(),
        }),
        members: members_of(&station_cards),
        admins: Vec::new(),
        admin_names: crate::config::admins(),
        cards: station_cards,
    };
    let who = Player {
        uuid: player,
        name,
        cards: held,
    };
    allowed(Some(&state), &who, right, false)
}
