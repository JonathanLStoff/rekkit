//! The operator commands under `/thaumrust_3`, to set up and read what the world makes by itself. The original has
//! none. The `node` commands are in [`aura`], the `research` commands in [`research`], `generate` in [`regen`].

use super::blocks::{alembic, crucible, warded_jar};
use super::items::casting_wand;
use super::worldgen::regen;
use super::{aura, config, flux_events, net, research};
use mod_api::*;
use rekkit_hooks::Game;
use tc::MOD_ID;
use tc::aspects::aspect::Aspect;
use tc::aura::flux::{EventSize, FluxEvent};
use tc::items::wand_vis::CastingWand;

/// A block whose contents `aspect` reads and writes. To add one, implement this and list it in [`HOLDERS`].
trait AspectHolder: Sync {
    /// How much of the aspect the block at `pos` holds; none if its block entity is missing.
    fn get(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect) -> Option<i32>;
    /// Makes it hold this much of the aspect, as far as it fits; false if its block entity is missing.
    fn set(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool;
}

/// By block id.
static HOLDERS: [(&str, &dyn AspectHolder); 3] = [
    (tc::alembic::BLOCK, &AlembicHolder),
    (tc::warded_jar::BLOCK, &WardedJarHolder),
    (tc::crucible::BLOCK, &CrucibleHolder),
];

struct CrucibleHolder;

impl AspectHolder for CrucibleHolder {
    fn get(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect) -> Option<i32> {
        crucible::get(game, pos).map(|crucible| crucible.aspects().amount(aspect))
    }

    fn set(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
        crucible::set_aspect(game, pos, aspect, amount)
    }
}

struct AlembicHolder;

impl AspectHolder for AlembicHolder {
    fn get(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect) -> Option<i32> {
        alembic::get(game, pos).map(|alembic| alembic.amount(aspect))
    }

    fn set(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
        alembic::set(game, pos, aspect, amount)
    }
}

struct WardedJarHolder;

impl AspectHolder for WardedJarHolder {
    fn get(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect) -> Option<i32> {
        warded_jar::get(game, pos).map(|jar| jar.amount(aspect))
    }

    fn set(&self, game: &mut Game, pos: [i32; 3], aspect: Aspect, amount: i32) -> bool {
        warded_jar::set(game, pos, aspect, amount)
    }
}

const COMMANDS: [&str; 6] = [
    "flux_event <pos:block_pos> <aspect:word> <size:word>",
    "aspect get <pos:block_pos> <aspect:word>",
    "aspect set <pos:block_pos> <aspect:word> <amount:integer>",
    "vis <player:player> <amount:integer>",
    "config get <option:word>",
    // Without a value a text option becomes empty.
    "config set <option:word> [value:text]",
];

#[derive(Debug, PartialEq)]
enum Order {
    FluxEvent([i32; 3], FluxEvent),
    GetAspect([i32; 3], Aspect),
    SetAspect([i32; 3], Aspect, i32),
    Vis(PlayerRef, i32),
    GetOption(String),
    SetOption(String, String),
}

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    aura::commands(event);
    research::commands(event);
    regen::commands(event);
    for usage in COMMANDS {
        let command = Command::op(&format!("{MOD_ID} {usage}"), 2);
        event.commands.push(command);
    }
}

/// Runs a command of this module, a `node`, `research` or `generate` command; false if it is another one.
pub fn run(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> bool {
    if aura::run_command(host, event)
        || research::run_command(host, event)
        || regen::run_command(host, event)
    {
        return true;
    }
    let command = &event.command;
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    let Some(order) = order(&words, &command.arguments) else {
        return false;
    };
    let told = match order.and_then(|order| obey(host, order)) {
        Ok(line) => host.commands().feedback(Text::literal(line)),
        Err(line) => host.commands().failure(Text::literal(line)),
    };
    if let Err(error) = told {
        log::error!("a command was not answered: {error:?}");
    }
    true
}

/// What a command asks for, or why it cannot; none if it is not one of ours.
fn order(words: &[&str], arguments: &[CommandArgument]) -> Option<Result<Order, String>> {
    let [MOD_ID, words @ ..] = words else {
        return None;
    };
    let given = Arguments(arguments);
    match words {
        ["flux_event"] => Some(given.flux_event()),
        ["aspect", "get"] => Some(given.get_aspect()),
        ["aspect", "set"] => Some(given.set_aspect()),
        ["vis"] => Some(given.vis()),
        ["config", "get"] => Some(given.word("option").map(|key| Order::GetOption(key.into()))),
        ["config", "set"] => Some(given.set_option()),
        _ => None,
    }
}

struct Arguments<'a>(&'a [CommandArgument]);

impl<'a> Arguments<'a> {
    fn value(&self, name: &str) -> Option<&'a CommandArgumentValue> {
        let argument = self.0.iter().find(|argument| argument.name == name)?;
        Some(&argument.value)
    }

    fn word(&self, name: &str) -> Result<&'a str, String> {
        match self.value(name) {
            Some(CommandArgumentValue::String(word)) => Ok(word),
            _ => Err(format!("No {name}")),
        }
    }

    fn pos(&self) -> Result<[i32; 3], String> {
        match self.value("pos") {
            Some(CommandArgumentValue::BlockPos(pos)) => Ok(*pos),
            _ => Err("No position".into()),
        }
    }

    fn aspect(&self) -> Result<Aspect, String> {
        let key = self.word("aspect")?;
        Aspect::from_key(key).ok_or_else(|| format!("No aspect {key}"))
    }

    fn amount(&self) -> Result<i32, String> {
        match self.value("amount") {
            Some(CommandArgumentValue::Integer(amount)) if *amount >= 0 => Ok(*amount),
            Some(CommandArgumentValue::Integer(amount)) => Err(format!("{amount} is less than 0")),
            _ => Err("No amount".into()),
        }
    }

    fn flux_event(&self) -> Result<Order, String> {
        let size = match self.word("size")? {
            "minor" => EventSize::Minor,
            "moderate" => EventSize::Moderate,
            "major" => EventSize::Major,
            other => return Err(format!("No event size {other}: minor, moderate or major")),
        };
        let aspect = self.aspect()?;
        Ok(Order::FluxEvent(self.pos()?, FluxEvent { aspect, size }))
    }

    fn get_aspect(&self) -> Result<Order, String> {
        Ok(Order::GetAspect(self.pos()?, self.aspect()?))
    }

    fn set_aspect(&self) -> Result<Order, String> {
        let (pos, aspect) = (self.pos()?, self.aspect()?);
        Ok(Order::SetAspect(pos, aspect, self.amount()?))
    }

    fn vis(&self) -> Result<Order, String> {
        match self.value("player") {
            Some(CommandArgumentValue::Player(player)) => Ok(Order::Vis(*player, self.amount()?)),
            _ => Err("No player".into()),
        }
    }

    fn set_option(&self) -> Result<Order, String> {
        let value = self.word("value").unwrap_or_default();
        Ok(Order::SetOption(self.word("option")?.into(), value.into()))
    }
}

/// Does what a command says. The answer, or why not.
fn obey(host: &mut dyn ServerHost, order: Order) -> Result<String, String> {
    match order {
        Order::FluxEvent(pos, event) => flux_event(host, pos, event),
        Order::GetAspect(pos, aspect) => {
            let (mut game, holder) = holder_at(host, pos)?;
            held(&mut game, holder, pos, aspect)
        }
        Order::SetAspect(pos, aspect, amount) => {
            let (mut game, holder) = holder_at(host, pos)?;
            if !holder.set(&mut game, pos, aspect, amount) {
                return Err(NO_CONTENTS.into());
            }
            held(&mut game, holder, pos, aspect)
        }
        Order::Vis(player, amount) => set_vis(host, player, amount),
        Order::GetOption(key) => config::option(host.config_files(), &key),
        Order::SetOption(key, value) => {
            let answer = config::set_option(host.config_files(), &key, &value)?;
            net::config_changed(host);
            Ok(answer)
        }
    }
}

fn flux_event(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    event: FluxEvent,
) -> Result<String, String> {
    let node = aura::nearest(host, pos.map(f64::from)).ok_or("No aura node")?;
    let key = node.key;
    if !flux_events::run(host, aura::DueEvent { key, event }) {
        return Err(format!("The event at aura node {key} did not work"));
    }
    aura::keep(host);
    Ok(format!("The event at aura node {key} worked"))
}

const NO_CONTENTS: &str = "The block has lost its contents";

fn holder_at(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
) -> Result<(Game<'_>, &'static dyn AspectHolder), String> {
    let game = Game::new(host).ok_or("The level is not loaded")?;
    let holder = holder_of(&game.native_block(pos))?;
    Ok((game, holder))
}

fn holder_of(block: &str) -> Result<&'static dyn AspectHolder, String> {
    let found = HOLDERS.iter().find(|(id, _)| *id == block);
    found
        .map(|(_, holder)| *holder)
        .ok_or_else(|| format!("{block} holds no aspects"))
}

fn held(
    game: &mut Game,
    holder: &dyn AspectHolder,
    pos: [i32; 3],
    aspect: Aspect,
) -> Result<String, String> {
    let amount = holder.get(game, pos, aspect).ok_or(NO_CONTENTS)?;
    Ok(format!("{}: {amount}", aspect.key()))
}

fn set_vis(host: &mut dyn ServerHost, player: PlayerRef, amount: i32) -> Result<String, String> {
    let living = host.living(player.entity());
    let held = living.and_then(|living| living.equipment(host, EquipmentSlot::MainHand));
    let id = held.map(|stack| stack.item().id(host));
    check_vis(id.as_deref(), amount)?;
    let place = ItemPlace::PlayerHand {
        player: player.uuid(),
        hand: Hand::Main,
    };
    if casting_wand::set_vis(host, &place, amount) {
        Ok(format!("vis: {amount}"))
    } else {
        Err("The wand could not be changed".into())
    }
}

/// Whether the held item is a casting wand that can store this much.
fn check_vis(held: Option<&str>, amount: i32) -> Result<(), String> {
    let wand = held.and_then(CastingWand::from_id);
    let wand = wand.ok_or("No casting wand in the main hand")?;
    if amount > wand.max_vis() {
        return Err(format!(
            "{} holds at most {} vis",
            wand.id(),
            wand.max_vis()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use CommandArgumentValue::{BlockPos, Integer};

    fn text(value: &str) -> CommandArgumentValue {
        CommandArgumentValue::String(value.into())
    }

    fn parse(
        words: &str,
        arguments: &[(&str, CommandArgumentValue)],
    ) -> Option<Result<Order, String>> {
        let words: Vec<&str> = words.split(' ').collect();
        let arguments: Vec<CommandArgument> = arguments
            .iter()
            .map(|(name, value)| CommandArgument::new((*name).into(), value.clone()))
            .collect();
        order(&words, &arguments)
    }

    fn error(words: &str, arguments: &[(&str, CommandArgumentValue)]) -> String {
        parse(words, arguments).unwrap().unwrap_err()
    }

    const POS: (&str, CommandArgumentValue) = ("pos", BlockPos([1, -2, 3]));

    #[test]
    fn every_command_is_read() {
        let read = |words, arguments: &[_]| parse(words, arguments).unwrap().unwrap();
        let fire = ("aspect", text("fire"));
        assert_eq!(
            read("thaumrust_3 aspect get", &[POS, fire.clone()]),
            Order::GetAspect([1, -2, 3], Aspect::Fire)
        );
        assert_eq!(
            read(
                "thaumrust_3 aspect set",
                &[POS, fire.clone(), ("amount", Integer(0))]
            ),
            Order::SetAspect([1, -2, 3], Aspect::Fire, 0)
        );
        for (word, size) in [
            ("minor", EventSize::Minor),
            ("moderate", EventSize::Moderate),
            ("major", EventSize::Major),
        ] {
            let aspect = Aspect::Fire;
            assert_eq!(
                read(
                    "thaumrust_3 flux_event",
                    &[POS, fire.clone(), ("size", text(word))]
                ),
                Order::FluxEvent([1, -2, 3], FluxEvent { aspect, size })
            );
        }
        let option = ("option", text("regen_key"));
        assert_eq!(
            read("thaumrust_3 config get", std::slice::from_ref(&option)),
            Order::GetOption("regen_key".into())
        );
        assert_eq!(
            read(
                "thaumrust_3 config set",
                &[option.clone(), ("value", text("a b"))]
            ),
            Order::SetOption("regen_key".into(), "a b".into())
        );
        assert_eq!(
            read("thaumrust_3 config set", &[option]),
            Order::SetOption("regen_key".into(), String::new())
        );
    }

    #[test]
    fn other_commands_are_left_alone() {
        assert_eq!(parse("railcraft vis", &[]), None);
        assert_eq!(parse("thaumrust_3 research give", &[]), None);
        assert_eq!(parse("thaumrust_3", &[]), None);
    }

    #[test]
    fn a_wrong_argument_is_an_error() {
        let (get, set) = ("thaumrust_3 aspect get", "thaumrust_3 aspect set");
        let fire = ("aspect", text("fire"));
        let unknown = ("aspect", text("ignis"));
        assert_eq!(error(get, &[POS, unknown]), "No aspect ignis");
        assert_eq!(error(get, &[POS]), "No aspect");
        assert_eq!(error(get, std::slice::from_ref(&fire)), "No position");
        assert_eq!(error(set, &[POS, fire.clone()]), "No amount");
        let less = ("amount", Integer(-1));
        assert_eq!(error(set, &[POS, fire.clone(), less]), "-1 is less than 0");
        assert_eq!(
            error(
                "thaumrust_3 flux_event",
                &[POS, fire, ("size", text("huge"))]
            ),
            "No event size huge: minor, moderate or major"
        );
        assert_eq!(
            error("thaumrust_3 vis", &[("amount", Integer(1))]),
            "No player"
        );
        assert_eq!(error("thaumrust_3 config get", &[]), "No option");
        assert_eq!(error("thaumrust_3 config set", &[]), "No option");
    }

    #[test]
    fn only_a_block_with_aspects_has_a_holder() {
        assert!(holder_of(tc::alembic::BLOCK).is_ok());
        assert!(holder_of(tc::warded_jar::BLOCK).is_ok());
        assert_eq!(
            holder_of("minecraft:stone").err().unwrap(),
            "minecraft:stone holds no aspects"
        );
    }

    #[test]
    fn vis_needs_a_wand_that_can_store_it() {
        let none = "No casting wand in the main hand";
        assert_eq!(check_vis(None, 1).unwrap_err(), none);
        assert_eq!(check_vis(Some("minecraft:stick"), 1).unwrap_err(), none);
        for wand in CastingWand::ALL {
            assert!(check_vis(Some(wand.id()), 0).is_ok());
            assert!(check_vis(Some(wand.id()), wand.max_vis()).is_ok());
            assert!(check_vis(Some(wand.id()), wand.max_vis() + 1).is_err());
        }
    }
}
