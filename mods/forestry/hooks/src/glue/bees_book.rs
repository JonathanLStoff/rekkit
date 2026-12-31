//! Which mutations a player knows (`BreedingTracker`), and the research notes that teach them.

use ::serde::{Deserialize, Serialize};
use fo::bees::{Condition, MUTATIONS, Mutation, species};
use mod_api::*;
use rekkit_hooks::{Game, component_text, game};

const NOTE: &str = "forestry:research_note";
const OWNER: &str = "owner";
const GREY: u32 = 0xFFAA_AAAA;
const GREEN: u32 = 0xFF55_FF55;
const YELLOW: u32 = 0xFFFF_FF55;
const GOLD: u32 = 0xFFFF_AA00;
const RED: u32 = 0xFFFF_5555;

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(NOTE);
    r.item_part(item, Note);
}

/// A mutation is written "parent-parent-result".
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Book {
    discovered: Vec<String>,
    researched: Vec<String>,
}

fn line(mutation: &Mutation) -> String {
    let [one, two] = mutation.parents;
    format!("{one}-{two}-{}", mutation.result)
}

fn file(owner: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("bees/{owner:032x}.json")).ok()
}

/// None when the file is damaged, so that nothing writes over it.
fn read(host: &dyn ServerHost, owner: u128) -> Option<Book> {
    let Ok(bytes) = host.world_data_files().read(&file(owner)?) else {
        return Some(Book::default());
    };
    ::serde_json::from_slice(&bytes)
        .map_err(|error| log::error!("forestry: a breeder's book is damaged: {error}"))
        .ok()
}

fn write(host: &dyn ServerHost, owner: u128, book: &Book) -> bool {
    let (Some(path), Ok(bytes)) = (file(owner), ::serde_json::to_vec(book)) else {
        return false;
    };
    let done = host.world_data_files().write(&path, &bytes);
    if let Err(error) = &done {
        log::error!("forestry: a breeder's book is not saved: {error:?}");
    }
    done.is_ok()
}

pub fn researched(host: &dyn ServerHost, owner: u128, mutation: &Mutation) -> bool {
    read(host, owner).is_some_and(|book| book.researched.contains(&line(mutation)))
}

pub fn discover(host: &dyn ServerHost, owner: u128, mutation: &Mutation) {
    let Some(mut book) = read(host, owner) else {
        return;
    };
    let line = line(mutation);
    if !book.discovered.contains(&line) {
        book.discovered.push(line);
        write(host, owner, &book);
    }
}

/// Writes who placed a housing into it.
pub fn claim(host: &mut dyn ServerHost, event: &SetPlacedByEvent<'_>) {
    let player = event
        .placer
        .and_then(|placer| host.living(placer)?.player(host));
    let Some(uuid) = player.map(|player| player.uuid()) else {
        return;
    };
    let mut game = Game::at(host, event.level);
    game.native_with_mod_block_entity(event.pos, |entity| {
        let text = format!("{uuid:032x}");
        entity
            .nbt
            .insert(OWNER.into(), Tag::String(text.as_str().into()));
    });
}

pub fn owner(nbt: &Compound) -> Option<u128> {
    match nbt.get(&OWNER.into())? {
        Tag::String(text) => u128::from_str_radix(&text.to_string_lossy(), 16).ok(),
        _ => None,
    }
}

/// `EnumNoteType.getEncodedMutation`; the original gives no species notes out.
fn noted(extra: Option<&str>) -> Option<&'static Mutation> {
    let all = component_text::read(extra?)?;
    let Tag::Compound(data) = all.get(&"minecraft:custom_data".into())? else {
        return None;
    };
    let Tag::Compound(inner) = data.get(&"INN".into())? else {
        return None;
    };
    let text = |key: &str| match inner.get(&key.into()) {
        Some(Tag::String(text)) => Some(text.to_string_lossy().to_string()),
        _ => None,
    };
    let (one, two, result) = (text("AL0")?, text("AL1")?, text("RST"));
    MUTATIONS.iter().find(|mutation| {
        mutation.of(&one, &two) && result.as_ref().is_none_or(|uid| mutation.result == uid)
    })
}

/// `Mutation.getSpecialConditions`.
fn condition(condition: &Condition) -> String {
    match condition {
        Condition::Heat(low, high) if low == high => {
            format!("Requires {} temperature.", low.title())
        }
        Condition::Heat(low, high) => format!(
            "Requires temperature between {} and {}.",
            low.title(),
            high.title()
        ),
        Condition::Wet(low, high) if low == high => format!("Requires {} humidity.", low.title()),
        Condition::Wet(low, high) => format!(
            "Requires humidity between {} and {}.",
            low.title(),
            high.title()
        ),
        Condition::Biome(land) => format!("Occurs within a {land:?} biome."),
        Condition::Dates(from, to) => {
            format!(
                "Occurs between {}.{}. and {}.{}.",
                from.1, from.0, to.1, to.0
            )
        }
        Condition::Below(block) => {
            let name = block.rsplit(':').next().unwrap_or(block).replace('_', " ");
            format!("Requires {name} as a foundation.")
        }
    }
}

/// `EnumMutateChance.rateChance`.
fn rated(chance: f32) -> &'static str {
    match chance {
        20.0.. => "HIGHEST",
        15.0.. => "HIGHER",
        12.0.. => "HIGH",
        10.0.. => "NORMAL",
        5.0.. => "LOW",
        _ => "LOWEST",
    }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let stack = game::seen(host, event.stack);
    if stack.item != NOTE {
        return;
    }
    let lines = match noted(stack.extra.as_deref()) {
        Some(mutation) => {
            let [one, two] = mutation.parents.map(|uid| species(uid).name);
            let mut lines = vec![
                ("Mutation discovered!".into(), GREEN),
                (format!("'{one}' and '{two}'."), YELLOW),
                (
                    format!("Chance for success is {}.", rated(mutation.chance)),
                    GREY,
                ),
                (
                    format!("New species is '{}'.", species(mutation.result).name),
                    GREY,
                ),
            ];
            lines.extend(mutation.conditions.iter().map(|c| (condition(c), GOLD)));
            lines
        }
        None => vec![
            (
                "It is impossible to decipher the washed out scribbles.".into(),
                RED,
            ),
            (
                "The note has become unreadable and is worthless.".into(),
                GREY,
            ),
        ],
    };
    let lines = lines.into_iter();
    event
        .lines
        .extend(lines.map(|(text, colour): (String, u32)| (Text::literal(text), colour)));
}

struct Note;

#[mod_api::horizon_part]
impl ItemPart for Note {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let uuid = event.player;
        let place = ItemPlace::PlayerHand {
            player: uuid,
            hand: event.hand,
        };
        let stack = place.stack(host)?;
        let extra = Game::new(host)?.stack(&stack).extra;
        let mutation = noted(extra.as_deref())?;
        let mut book = read(host, uuid)?;
        let player = host.player(uuid)?;
        let line = line(mutation);
        if book.researched.contains(&line) {
            let known = "You already memorized this information.";
            let _ = player.tell(host, Text::literal(known));
            return None;
        }
        if !book.discovered.contains(&line) {
            book.discovered.push(line.clone());
        }
        book.researched.push(line);
        if !write(host, uuid, &book) {
            return None;
        }
        let _ = host.transaction(|host, tx| {
            let took = place.extract(host, tx, &ItemResource::of(&stack), 1);
            (took == 1).then_some(()).ok_or(())
        });
        let [one, two] = mutation.parents.map(|uid| species(uid).name);
        let made = species(mutation.result).name;
        let lines = [
            "You memorize the note and dispose of the crumpled scrap of paper.".to_string(),
            format!(
                "You feel more confident in your ability to breed {one} with {two} to make {made}!"
            ),
        ];
        for line in lines {
            let _ = player.tell(host, Text::literal(line));
        }
        Some(InteractionResult::Success)
    }
}
