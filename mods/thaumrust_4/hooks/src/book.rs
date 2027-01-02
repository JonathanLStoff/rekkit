mod browser;
mod pages;

use crate::{knowledge, stack};
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use tc::puzzle::Note;
use tc::research::Entry;
use tc::save::Knowledge;
use tc::trees::Dice;

pub const ID: &str = "thaumrust_4";
const BOOK: &str = "thaumrust_4:thaumonomicon";
const TOOLS: &str = "thaumrust_4:scribing_tools";
const NOTE: &str = "thaumrust_4:research_notes";
const PAPER: &str = "minecraft:paper";
const NOTE_KEY: &str = "note";
const SLOTS: usize = 36;
const INVENTORY_KEY: &str = "key.inventory";

pub enum State {
    Browser,
    Pages(String, usize),
}

pub struct Ui {
    pub state: State,
    pub category: usize,
    pub scroll: [f32; 2],
    pub pane: [f32; 2],
    pub last: Option<[f32; 2]>,
    pub closing: bool,
}

#[derive(PayloadCodec)]
struct Pick {
    key: String,
}

static TO_SERVER: OnceLock<ToServer<Pick>> = OnceLock::new();
static UI: Mutex<Option<Ui>> = Mutex::new(None);
static MEMORY: Mutex<(usize, [f32; 2])> = Mutex::new((0, [0.0, 0.0]));
static PENDING: Mutex<Option<String>> = Mutex::new(None);
static TICKS: AtomicU32 = AtomicU32::new(0);

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn ticks() -> u32 {
    TICKS.load(Ordering::Relaxed)
}

struct Use;

#[mod_api::horizon_part]
impl ItemPart for Use {
    fn use_item(&self, host: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        host.mod_screen_open(ID)
            .then_some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(BOOK);
    r.item_part(item, Use);

    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Pick>(
        PayloadId(format!("{ID}:thaumonomicon_pick")),
        |pick, context| {
            let player = context.player().map_err(|error| format!("{error:?}"))?;
            let host = context
                .server_host()
                .map_err(|error| format!("{error:?}"))?;
            pick_research(host, player.uuid(), &pick.key);
            Ok(())
        },
    );
    let _ = TO_SERVER.set(to_server);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    TICKS.fetch_add(1, Ordering::Relaxed);
    let open = host.mod_screen() == Some(ID);
    {
        let mut slot = lock(&UI);
        if !open || slot.as_ref().is_some_and(|ui| ui.closing) {
            let was = slot.take();
            drop(slot);
            if let Some(ui) = was {
                *lock(&MEMORY) = (ui.category, ui.scroll);
            }
            if open {
                host.mod_screen_close(ID);
            }
        } else if slot.is_none() {
            let (category, scroll) = *lock(&MEMORY);
            *slot = Some(Ui {
                state: State::Browser,
                category,
                scroll,
                pane: [0.0; 2],
                last: None,
                closing: false,
            });
        }
    }
    let pick = lock(&PENDING).take();
    if let (Some(key), Some(to_server)) = (pick, TO_SERVER.get()) {
        let _ = to_server.send(host, &Pick { key });
    }
}

fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    if host.mod_screen() != Some(ID) {
        return None;
    }
    lock(&UI).as_mut().map(f)
}

pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    with(host, |ui| {
        let inventory = host
            .all_keybinds()
            .iter()
            .any(|bind| bind.owner.is_empty() && bind.id == INVENTORY_KEY && bind.key == key);
        if inventory {
            ui.closing = true;
            return true;
        }
        if key == "escape" && matches!(ui.state, State::Pages(..)) {
            ui.state = State::Browser;
            return true;
        }
        false
    })
    .unwrap_or(false)
}

pub fn press(host: &dyn ClientHost, at: [f32; 2]) -> bool {
    with(host, |ui| {
        if let Some(key) = browser::press(ui, at) {
            *lock(&PENDING) = Some(key);
        }
    })
    .is_some()
}

pub fn drag(host: &dyn ClientHost, at: [f32; 2]) -> bool {
    with(host, |ui| {
        if let Some(last) = ui.last {
            browser::pan(ui, [at[0] - last[0], at[1] - last[1]]);
        }
        ui.last = Some(at);
    })
    .is_some()
}

pub fn release(host: &dyn ClientHost) {
    with(host, |ui| ui.last = None);
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    with(host, |ui| browser::paint(host, draw, ui, mouse));
}

fn pick_research(host: &mut dyn ServerHost, player: u128, key: &str) {
    let book = knowledge::book();
    let Some(entry) = book.get(key) else {
        return;
    };
    let Some(know) = knowledge::with(player, Knowledge::clone) else {
        return;
    };
    if !book.can_unlock(key, &know) {
        return;
    }
    if entry.flags.secondary && !entry.tags.is_empty() {
        purchase(host, player, entry);
    } else {
        make_note(host, player, entry);
    }
}

fn purchase(host: &mut dyn ServerHost, player: u128, entry: &Entry) {
    knowledge::change(host, player, |k| {
        let affordable = entry
            .tags
            .iter()
            .all(|(tag, amount)| k.pools.get(tag).copied().unwrap_or(0) >= *amount);
        if !affordable {
            return;
        }
        for (tag, amount) in &entry.tags {
            *k.pools.entry(tag.clone()).or_insert(0) -= *amount;
        }
        knowledge::book().complete(&entry.key, k);
    });
}

fn make_note(host: &mut dyn ServerHost, player: u128, entry: &Entry) {
    let Some(mut game) = Game::new(host).map(|g| g.with_player(player, None)) else {
        return;
    };
    let Some(paper) = (0..SLOTS).find(|&i| game.slot(i).is_some_and(|s| s.item == PAPER)) else {
        return;
    };
    let Some(tools) = (0..SLOTS).find(|&i| game.slot(i).is_some_and(|s| s.item == TOOLS)) else {
        return;
    };
    let (Some(paper_stack), Some(tool_stack)) = (game.slot(paper), game.slot(tools)) else {
        return;
    };
    let target = if paper_stack.count <= 1 {
        paper
    } else {
        match (0..SLOTS).find(|&i| game.slot(i).is_none()) {
            Some(free) => free,
            None => return,
        }
    };
    let mut blank = paper_stack.clone();
    blank.item = NOTE.to_owned();
    blank.count = 1;
    blank.damage = 0;
    blank.extra = None;
    let Some(mut item) = game.engine(&blank) else {
        return;
    };
    let note = Note::new(
        &entry.key,
        &entry.tag_list(),
        entry.complexity,
        &mut Roll::new(),
    );
    stack::write(&mut item, NOTE_KEY, &note);
    let note_stack = game.stack(&item);

    if paper_stack.count > 1 {
        let mut rest = paper_stack.clone();
        rest.count -= 1;
        game.set_slot(paper, Some(&rest));
    }
    game.set_slot(target, Some(&note_stack));
    let mut used = tool_stack.clone();
    used.damage += 1;
    game.set_slot(tools, Some(&used));
}

struct Roll(u64);

impl Roll {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos());
        Roll(u64::try_from(nanos).unwrap_or(1) | 1)
    }
}

impl Dice for Roll {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 % u64::from(bound.max(1))).unwrap_or(0)
    }
}
