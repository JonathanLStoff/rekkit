use std::collections::BTreeMap;
use std::sync::Mutex;

<<<<<<< HEAD
=======
use rustbm::sentry::access::{AccessLevel, NBT_ID, NBT_USERNAME, UserAccess, UserList};
use rustbm::sentry::terminal::{Action, Platform, Terminal};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use rustbm::sentry::access::{AccessLevel, NBT_ID, NBT_USERNAME, UserAccess, UserList};
use rustbm::sentry::terminal::{Action, Platform, Terminal};

use super::platform::{GUN, RAILGUN};
use super::railgun;
use super::screens::AMMUNITION;
use super::turret;
use crate::glue::{field, machine};

const AIR: &str = "minecraft:air";

pub const ROW: i32 = 1000;

pub(super) const CONSOLE: &str = "console";
const USERS: &str = "Users";

static TERMINALS: Mutex<BTreeMap<(String, [i32; 3]), Terminal>> = Mutex::new(BTreeMap::new());

static LINES: Mutex<BTreeMap<u128, String>> = Mutex::new(BTreeMap::new());

pub fn button(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128, access: bool, id: i32) -> bool {
    let typed = field::split(id).map(|(_, c)| c);
    let row = (access && typed.is_none() && id >= ROW).then(|| (id - ROW) as usize);
    if typed.is_none() && row.is_none() {
        return false;
    }
    let Some(sender) = host.player(uuid).and_then(|player| player.name(&*host)) else {
        return true;
    };
    let Some(mut game) = Game::new(host) else {
        return true;
    };
    if game.native_block(pos) != AMMUNITION {
        return true;
    }
    let users = users_at(&mut game, pos);
    let line = match (typed, row) {
        (_, Some(index)) => users.users().get(index).map(|user| {
            format!(
                "access set {} {}",
                user.username,
                next(user.level).display_name()
            )
        }),
        (Some('\r'), None) => {
            let text = take_line(uuid);
            match access {
                true => (!text.is_empty()).then(|| access_command(&text, &users)),
                false => Some(text),
            }
        }
        (Some(c), None) => {
            edit_line(uuid, c);
            None
        }
        (None, None) => None,
    };
    if let Some(line) = line {
        run(&mut game, pos, sender.as_str(), &line);
    }
    true
}

pub fn show(nbt: &mut Compound, dimension: &str, pos: [i32; 3]) {
    let lines = TERMINALS.lock().ok().and_then(|all| {
        all.get(&(dimension.to_owned(), pos))
            .map(|terminal| texts(terminal.lines()))
    });
    match lines {
        Some(lines) => nbt.insert(CONSOLE.into(), Tag::List(lines)),
        None => nbt.remove(&CONSOLE.into()),
    };
}

pub fn console_lines(nbt: &Compound) -> Vec<String> {
    match nbt.get(&CONSOLE.into()) {
        Some(Tag::List(list)) => list
            .iter()
            .filter_map(|tag| match tag {
                Tag::String(text) => Some(text.to_string_lossy().to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn users_of(nbt: &Compound) -> UserList {
    let Some(Tag::List(list)) = nbt.get(&USERS.into()) else {
        return UserList::default();
    };
    UserList::load(list.iter().filter_map(|tag| match tag {
        Tag::Compound(user) => match user.get(&NBT_USERNAME.into()) {
            Some(Tag::String(name)) => Some(UserAccess::load(
                name.to_string_lossy().to_string(),
                machine::int(user, NBT_ID),
            )),
            _ => None,
        },
        _ => None,
    }))
}

pub fn next(level: AccessLevel) -> AccessLevel {
    AccessLevel::from_ordinal(match level.ordinal() + 1 {
        5.. => 1,
        rank => rank,
    })
}

fn users_at(game: &mut Game, pos: [i32; 3]) -> UserList {
    let nbt = game
        .native_with_mod_block_entity(pos, |board| board.nbt.clone())
        .unwrap_or_default();
    users_of(&nbt)
}

fn access_command(name: &str, users: &UserList) -> String {
    let listed = users
        .users()
        .iter()
        .any(|user| user.username.eq_ignore_ascii_case(name));
    match listed {
        true => format!("users remove {name}"),
        false => format!("users add {name}"),
    }
}

fn edit_line(uuid: u128, c: char) {
    let Ok(mut lines) = LINES.lock() else {
        return;
    };
    let line = lines.entry(uuid).or_default();
    match c {
        '\u{8}' => {
            line.pop();
        }
        _ if !c.is_control() && line.chars().count() < field::LINE_MAX => line.push(c),
        _ => {}
    }
}

fn take_line(uuid: u128) -> String {
    LINES
        .lock()
        .map(|mut lines| lines.remove(&uuid).unwrap_or_default())
        .unwrap_or_default()
}

fn texts(lines: &[String]) -> Vec<Tag> {
    lines
        .iter()
        .map(|text| Tag::String(text.as_str().into()))
        .collect()
}

fn run(game: &mut Game, pos: [i32; 3], sender: &str, line: &str) {
    let dimension = game.level.dimension_id().to_owned();
    let mut users = users_at(game, pos);
    let key = (dimension, pos);
    let (lines, action) = {
        let Ok(mut all) = TERMINALS.lock() else {
            return;
        };
        let terminal = all.entry(key.clone()).or_default();
        let action = terminal.enter(
            sender,
            line,
            &Platform {
                users: &users,
                position: pos,
            },
        );
        (terminal.lines().to_vec(), action)
    };
    match action {
        Some(Action::DestroyPlatform) => {
            destroy_platform(game, pos);
            if let Ok(mut all) = TERMINALS.lock() {
                all.remove(&key);
            }
            return;
        }
        Some(Action::DestroyTurret) => destroy_turret(game, pos),
        Some(Action::SetAccess { user, level }) => users = set_level(&users, user, level),
        Some(Action::AddUser(name)) => users.add(name, AccessLevel::User, true),
        Some(Action::RemoveUser(name)) => {
            users.remove(name);
        }
        None => {}
    }
    let _ = game.native_with_mod_block_entity(pos, |board| {
        board.nbt.insert(CONSOLE.into(), Tag::List(texts(&lines)));
        write_users(&mut board.nbt, &users);
    });
    game.sync(pos);
}

fn destroy_platform(game: &mut Game, pos: [i32; 3]) {
    let drops = game.block_drops(pos);
    game.set_block(pos, AIR);
    for stack in drops {
        game.pop_resource(pos, stack);
    }
}

fn destroy_turret(game: &mut Game, pos: [i32; 3]) {
    let turret = [pos[0], pos[1] + 1, pos[2]];
    let id = game.native_block(turret);
    if id != GUN && id != RAILGUN {
        return;
    }
    let dimension = game.level.dimension_id().to_owned();
    if id == GUN {
        turret::drop_kept(&dimension, turret);
    } else {
        railgun::drop_kept(&dimension, turret);
        for seat in railgun::seats(game, turret) {
            seat.discard(game.host);
        }
        machine::clear_later(&dimension, vec![[turret[0], turret[1] + 1, turret[2]]]);
    }
    game.set_block(turret, AIR);
    game.pop_resource(
        turret,
        Stack {
            item: id,
            count: 1,
            damage: 0,
            extra: None,
        },
    );
}

fn set_level(users: &UserList, name: &str, level: AccessLevel) -> UserList {
    UserList::load(users.users().iter().map(|user| UserAccess {
        level: if user.username.eq_ignore_ascii_case(name) {
            level
        } else {
            user.level
        },
        ..user.clone()
    }))
}

fn write_users(nbt: &mut Compound, users: &UserList) {
    let list = users
        .saved()
        .map(|user| {
            let mut entry = Compound::default();
            entry.insert(
                NBT_USERNAME.into(),
                Tag::String(user.username.as_str().into()),
            );
            entry.insert(NBT_ID.into(), Tag::Int(user.level.ordinal()));
            Tag::Compound(entry)
        })
        .collect();
    nbt.insert(USERS.into(), Tag::List(list));
}
