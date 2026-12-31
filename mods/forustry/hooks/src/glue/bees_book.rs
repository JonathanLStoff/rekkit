use ::serde::{Deserialize, Serialize};
use fo::bees::{Condition, Mutation};
use fo::research::{Cross, name};
use mod_api::*;
use rekkit_hooks::{Game, component_text, game};

const NOTE: &str = "forustry:research_note";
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

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Book {
    discovered: Vec<String>,
    researched: Vec<String>,
}

pub fn line([one, two]: [&str; 2], result: &str) -> String {
    format!("{one}-{two}-{result}")
}

pub fn memorised(host: &dyn ServerHost, owner: u128) -> Vec<String> {
    read(host, owner)
        .map(|book| book.researched)
        .unwrap_or_default()
}

pub fn pages(host: &dyn ServerHost, owner: u128) -> Vec<u8> {
    let book = read(host, owner).unwrap_or_default();
    let known = |cross: &Cross| {
        let line = line(cross.parents, cross.result);
        if book.researched.contains(&line) {
            2
        } else {
            u8::from(book.discovered.contains(&line))
        }
    };
    Cross::all().iter().map(known).collect()
}

fn file(owner: u128) -> Option<ConfigPath> {
    ConfigPath::new(&format!("bees/{owner:032x}.json")).ok()
}

fn read(host: &dyn ServerHost, owner: u128) -> Option<Book> {
    let Ok(bytes) = host.world_data_files().read(&file(owner)?) else {
        return Some(Book::default());
    };
    ::serde_json::from_slice(&bytes)
        .map_err(|error| log::error!("forustry: a breeder's book is damaged: {error}"))
        .ok()
}

fn write(host: &dyn ServerHost, owner: u128, book: &Book) -> bool {
    let (Some(path), Ok(bytes)) = (file(owner), ::serde_json::to_vec(book)) else {
        return false;
    };
    let done = host.world_data_files().write(&path, &bytes);
    if let Err(error) = &done {
        log::error!("forustry: a breeder's book is not saved: {error:?}");
    }
    done.is_ok()
}

pub fn researched(host: &dyn ServerHost, owner: u128, mutation: &Mutation) -> bool {
    memorised(host, owner).contains(&line(mutation.parents, mutation.result))
}

pub fn discover(host: &dyn ServerHost, owner: u128, mutation: &Mutation) {
    let Some(mut book) = read(host, owner) else {
        return;
    };
    let line = line(mutation.parents, mutation.result);
    if !book.discovered.contains(&line) {
        book.discovered.push(line);
        write(host, owner, &book);
    }
}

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

fn noted(extra: Option<&str>) -> Option<Cross> {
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
    Cross::all().into_iter().find(|mutation| {
        mutation.of(&one, &two) && result.as_deref().is_none_or(|uid| mutation.result == uid)
    })
}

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
            let [one, two] = mutation.parents.map(name);
            let mut lines = vec![
                ("Mutation discovered!".into(), GREEN),
                (format!("'{one}' and '{two}'."), YELLOW),
                (
                    format!("Chance for success is {}.", rated(mutation.chance)),
                    GREY,
                ),
                (format!("New species is '{}'.", name(mutation.result)), GREY),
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
        let line = line(mutation.parents, mutation.result);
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
        let [one, two] = mutation.parents.map(name);
        let made = name(mutation.result);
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
