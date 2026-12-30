//! `/ob_inventory`: saves what a player carries, gives it back, or throws a saved inventory on the
//! ground (`CommandInventory`).

use std::collections::BTreeMap;

use mod_api::*;
use ox::death::command::{Bag, MAIN, Wanted, restore};
use ox::death::store::{Id, Kind};
use rekkit_hooks::game::Game;

use super::grave::drop_near;
use super::store;

const COMMAND: &str = "ob_inventory";
/// The permission of an operator, as the original asks for.
const LEVEL: u8 = 4;
/// The slots of a player that a file knows.
const SLOTS: usize = 41;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.register_command_argument("dump", Files);
    r.register_command_argument("part", Parts);
}

pub fn register_commands(event: &mut RegisterCommandsEvent<'_>) {
    let usages = [
        "ob_inventory store <player:player>",
        "ob_inventory restore <player:player> <file:openblocks:dump>",
        "ob_inventory spawn <file:openblocks:dump> [target:openblocks:part] [index:word]",
    ];
    let commands = usages.map(|usage| Command::op(usage, LEVEL));
    event.commands.extend(commands);
}

/// The id of a saved inventory.
struct Files;

impl CommandArgumentType for Files {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Word
    }

    /// Whether there is such a file is seen when the command runs.
    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        Ok(input.into())
    }

    fn suggest(&self, _: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        let ids = store::matching(prefix).into_iter();
        ids.map(CommandSuggestion::new).collect()
    }
}

/// The part of a saved inventory.
struct Parts;

impl CommandArgumentType for Parts {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Word
    }

    /// Whether the file has such a part is seen when the command runs.
    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        Ok(input.into())
    }

    /// The port writes no other part, and the file is not known here.
    fn suggest(&self, _: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        let fits = MAIN.starts_with(prefix);
        fits.then(|| CommandSuggestion::new(MAIN))
            .into_iter()
            .collect()
    }
}

/// Why a command did nothing: a line of the language file and what stands in it.
type Failure = (&'static str, Vec<Text>);

const NO_INVENTORY: &str = "openblocks.misc.cant_restore_inventory";

/// False if it is another command.
pub fn run(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let done = match words[..] {
        [COMMAND, "store"] => save(host, command),
        [COMMAND, "restore"] => give_back(host, command),
        [COMMAND, "spawn"] => spawn(host, command),
        _ => return false,
    };
    let told = match done {
        Ok(Some(line)) => host.commands().feedback(line),
        Ok(None) => Ok(()),
        Err((key, values)) => host.commands().failure(Text::translate(key, values)),
    };
    if let Err(error) = told {
        log::warn!("/{COMMAND} has no answer: {error:?}");
    }
    true
}

fn text<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name)? {
        CommandArgumentValue::String(value) | CommandArgumentValue::Custom { value, .. } => {
            Some(value)
        }
        _ => None,
    }
}

fn player(command: &CommandInvocation) -> Option<PlayerRef> {
    match command.argument("player")? {
        CommandArgumentValue::Player(player) => Some(*player),
        _ => None,
    }
}

fn save(host: &dyn ServerHost, command: &CommandInvocation) -> Result<Option<Text>, Failure> {
    let player = player(command);
    let name = player
        .and_then(|player| player.name(host))
        .unwrap_or_default();
    let saved = player
        .ok_or_else(|| "there is no player".to_owned())
        .and_then(|player| store::store_player(host, player, Kind::Command));
    match saved {
        Ok((_, path)) => {
            let line = Text::translate(
                "openblocks.misc.stored_inventory",
                vec![Text::literal(path)],
            );
            Ok(Some(line))
        }
        Err(error) => {
            log::warn!("Failed to store inventory, player {name}: {error}");
            Err(("openblocks.misc.cant_store", vec![Text::literal(name)]))
        }
    }
}

fn load(host: &dyn ServerHost, command: &CommandInvocation) -> Option<store::Saved> {
    store::read(host, &Id::parse(text(command, "file")?)?)
}

fn give_back(
    host: &mut dyn ServerHost,
    command: &CommandInvocation,
) -> Result<Option<Text>, Failure> {
    let player = player(command);
    let name = player
        .and_then(|player| player.name(&*host))
        .unwrap_or_default();
    let name = vec![Text::literal(name)];
    let failed = |name| ("openblocks.misc.cant_restore_player", name);
    let living = player.and_then(|player| {
        // A dead one takes nothing.
        let living = host.living(player.entity())?;
        living.health(&*host).filter(|&health| health > 0.0)?;
        Some(player)
    });
    let Some((player, saved)) = living.zip(load(&*host, command)) else {
        return Err(failed(name));
    };
    if let Some(stacks) = saved.main {
        let Some(carried) = player.inventory_slots(&*host) else {
            return Err(failed(name));
        };
        let carried = carried
            .into_iter()
            .map(|(slot, stack)| (slot as usize, stack));
        let mut bag = Carried {
            player,
            slots: if saved.is_of_player { SLOTS } else { BAG },
            stacks: carried.collect(),
            host,
        };
        let left = restore(stacks, &mut bag);
        for stack in left {
            throw(host, player, stack);
        }
    }
    Ok(Some(Text::translate(
        "openblocks.misc.restored_inventory",
        name,
    )))
}

/// The slots that take anything.
const BAG: usize = 36;

/// What the player carries while he gets more.
struct Carried<'a> {
    host: &'a mut dyn ServerHost,
    player: PlayerRef,
    /// How many of his slots the numbers of the file mean.
    slots: usize,
    stacks: BTreeMap<usize, ItemStack>,
}

impl Bag for Carried<'_> {
    type Stack = ItemStack;

    fn is_free(&self, slot: usize) -> bool {
        !self.stacks.contains_key(&slot)
    }

    fn holds(&self, slot: usize, stack: &ItemStack) -> bool {
        slot < self.slots && self.stacks.get(&slot) == Some(stack)
    }

    fn swap(&mut self, slot: usize, stack: ItemStack) -> Result<Option<ItemStack>, ItemStack> {
        if slot >= self.slots {
            return Err(stack);
        }
        let put = Some(stack.clone());
        match self.player.set_inventory_slot(self.host, slot as u32, put) {
            Ok(()) => Ok(self.stacks.insert(slot, stack)),
            Err(error) => {
                log::debug!("slot {slot} does not take a stack: {error:?}");
                Err(stack)
            }
        }
    }
}

/// What has no room falls at his feet.
fn throw(host: &mut dyn ServerHost, player: PlayerRef, stack: ItemStack) {
    let kept = match player.drop_stack(host, stack.clone(), false) {
        Ok(kept) => kept,
        Err(error) => {
            log::warn!("a stack is not thrown: {error:?}");
            Some(stack)
        }
    };
    let place = player.level(&*host).zip(player.entity().position(&*host));
    if let (Some(stack), Some((level, at))) = (kept, place) {
        let feet = at.map(|v| v.floor() as i32);
        drop_near(&mut Game::at(host, level), feet, stack);
    }
}

fn spawn(host: &mut dyn ServerHost, command: &CommandInvocation) -> Result<Option<Text>, Failure> {
    let saved = load(&*host, command).ok_or((NO_INVENTORY, vec![]))?;
    let part = text(command, "target").unwrap_or(MAIN);
    let stacks = store::part_of(saved, part).ok_or_else(|| match part {
        MAIN => (NO_INVENTORY, vec![]),
        _ => {
            let part = Text::literal(part);
            ("openblocks.misc.invalid_sub_inventory", vec![part])
        }
    })?;
    let wanted = Wanted::parse(text(command, "index"));
    let wanted = wanted.ok_or(("openblocks.misc.invalid_index", vec![]))?;
    let stacks = wanted.of(stacks);
    let stacks = stacks.ok_or(("openblocks.misc.empty_slot", vec![]))?;
    let dimension = command.dimension.id(&*host);
    let level = dimension.and_then(|dimension| host.level(&dimension));
    let level = level.ok_or((NO_INVENTORY, vec![]))?;
    let at = command.position.map(|v| v.floor() as i32);
    let mut game = Game::at(host, level);
    for stack in stacks {
        drop_near(&mut game, at, stack);
    }
    Ok(None)
}
