//! `/flimflam` plays a prank on a player, `/luck` shows or changes the luck of one
//! (`CommandFlimFlam`, `CommandLuck`).

use mod_api::*;
use ox::enchant::commands::{INVALID, added, completions, prank};

use super::{luck, registry};

const FLIM_FLAM: &str = "flimflam";
const LUCK: &str = "luck";
/// The permission of an operator, as the original asks for.
const LEVEL: u8 = 4;

/// The last word is none the commands know: with it, or without a player, they say so themselves.
const USAGES: [&str; 4] = [
    "flimflam",
    "flimflam <player:player> [effect:openblocks:flim_flam] [more:text]",
    "luck",
    "luck <player:player> [amount:openblocks:luck_amount] [more:text]",
];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.register_command_argument("flim_flam", Effects);
    r.register_command_argument("luck_amount", Amount);
}

pub fn register_commands(event: &mut RegisterCommandsEvent<'_>) {
    let commands = USAGES.map(|usage| Command::op(usage, LEVEL));
    event.commands.extend(commands);
}

/// The key of a prank. Whether there is one is seen when the command runs.
struct Effects;

impl CommandArgumentType for Effects {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Word
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        Ok(input.into())
    }

    fn suggest(&self, _: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        completions(prefix, registry::pranks())
            .map(CommandSuggestion::new)
            .collect()
    }
}

/// What is added to the luck. Whether it is a number is seen when the command runs.
struct Amount;

impl CommandArgumentType for Amount {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Word
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        Ok(input.into())
    }

    fn suggest(&self, _: Option<&CommandSender>, _: &str) -> Vec<CommandSuggestion> {
        Vec::new()
    }
}

/// False if it is another command.
pub fn run(host: &mut dyn ServerHost, command: &CommandInvocation) -> bool {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let done = match words[..] {
        [FLIM_FLAM] => flim_flam(host, command),
        [LUCK] => change_luck(host, command),
        _ => return false,
    };
    let told = match done {
        Ok(line) => host.commands().feedback(line),
        Err(key) => host.commands().failure(Text::translate(key, vec![])),
    };
    if let Err(error) = told {
        log::warn!("/{} has no answer: {error:?}", words[0]);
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

/// The player of the command, if it has as many words as it takes.
fn target(command: &CommandInvocation) -> Result<PlayerRef, &'static str> {
    match command.argument("player") {
        Some(CommandArgumentValue::Player(player)) if command.argument("more").is_none() => {
            Ok(*player)
        }
        _ => Err(INVALID),
    }
}

fn line(host: &dyn ServerHost, key: &str, player: PlayerRef, value: String) -> Text {
    let name = player.name(host).unwrap_or_default();
    Text::translate(key, vec![Text::literal(name), Text::literal(value)])
}

/// The luck stays as it is.
fn flim_flam(host: &mut dyn ServerHost, command: &CommandInvocation) -> Result<Text, &'static str> {
    let player = target(command)?;
    let level = player.level(&*host);
    let prank = prank(text(command, "effect"), registry::pranks(), |bound| {
        let drawn = level.and_then(|level| {
            level.with_random(host, |random| random.next_int_bound(bound).unwrap_or(0))
        });
        drawn.unwrap_or(0)
    })?;
    if !registry::play(host, player, prank) {
        return Err("openblocks.misc.command.flim_flam_failed");
    }
    if command.player() != Some(player) {
        let line = Text::translate("openblocks.misc.command.flim_flam_target", vec![]);
        let _ = player.tell(host, line);
    }
    let key = "openblocks.misc.command.flim_flam_source";
    Ok(line(&*host, key, player, prank.key.into()))
}

fn change_luck(
    host: &mut dyn ServerHost,
    command: &CommandInvocation,
) -> Result<Text, &'static str> {
    let player = target(command)?;
    let mut key = "openblocks.misc.command.luck_current";
    if let Some(amount) = text(command, "amount") {
        let luck = added(luck::luck(host, player), amount)?;
        luck::set_luck(host, player, luck);
        key = "openblocks.misc.command.luck_added";
    }
    let luck = luck::luck(host, player);
    Ok(line(&*host, key, player, luck.to_string()))
}
