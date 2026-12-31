use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::Game;
use rekkit_hooks::conduit;
use rekkit_hooks::page::Page;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tubestuff::ID;
use tubestuff::buffer::{self as rules, SLOTS};

const NAME: &str = "buffer";
const PICTURE: &str = "tubestuff:gui/buffer";
const WINDOW: [f32; 2] = [176.0, 150.0];
const SLOT_ORIGIN: [f32; 2] = [8.0, 18.0];
const PITCH: f32 = 18.0;
const COLUMNS: usize = 9;
const PLAYER: [f32; 2] = [8.0, 68.0];
const PULSE_TICKS: i32 = 3;

pub type Key = (String, [i32; 3]);

#[derive(Default)]
pub struct Router {
    pub counter: i32,
    pub powered: bool,
    pub pulse: i32,
    pub pending: Option<usize>,
    pub notify: Vec<i32>,
}

static ROUTERS: Mutex<BTreeMap<Key, Router>> = Mutex::new(BTreeMap::new());

pub fn key(level: LevelRef, pos: [i32; 3]) -> Key {
    (format!("{level:?}"), pos)
}

pub fn routers() -> MutexGuard<'static, BTreeMap<Key, Router>> {
    ROUTERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    routers().clear();
}

pub fn register(r: &mut dyn Registrar) -> BlockEntityTypeKey {
    let id = format!("{ID}:{NAME}");
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    let block = r.block_key(&id);
    if let Err(error) = r.block_entity_part(&entity, Buffer) {
        log::error!("{id}: {error:?}");
    }
    let all = || (0..SLOTS).collect::<Vec<_>>();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(id.as_str().into()),
            inputs: all(),
            outputs: all(),
            faces: std::array::from_fn(|_| all()),
        },
    );
    entity
}

fn set_power(game: &mut Game, pos: [i32; 3], on: bool) {
    game.native_set_block_property(pos, "powered", if on { "true" } else { "false" });
    game.native_update_signal_neighbors(pos);
}

fn override_nbt(nbt: &Compound) -> bool {
    matches!(nbt.get(&"override".into()), Some(Tag::Int(1)))
}

pub fn override_on(game: &mut Game, pos: [i32; 3]) -> bool {
    game.native_with_mod_block_entity(pos, |o| override_nbt(&o.nbt))
        .unwrap_or(false)
}

pub fn set_override(game: &mut Game, pos: [i32; 3], on: bool) {
    game.native_with_mod_block_entity(pos, |o| {
        o.nbt.insert("override".into(), Tag::Int(i32::from(on)));
    });
}

fn run(
    game: &mut Game,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
    override_mode: bool,
    router: &mut Router,
) -> bool {
    if router.powered {
        router.pulse -= 1;
        if router.pulse <= 0 {
            router.powered = false;
            set_power(game, pos, false);
        }
    }
    if router.counter > 0 {
        router.counter -= 1;
        return false;
    }
    let filled = (0..SLOTS)
        .filter(|&at| items.get(at).is_some_and(Option::is_some))
        .count();
    router.counter = rules::delay(filled);
    if filled == 0 {
        return false;
    }
    let mut changed = false;
    let source = if override_mode {
        match router.pending.take() {
            Some(at) => at,
            None => return false,
        }
    } else {
        let info: Vec<(u32, u32)> = (0..SLOTS)
            .map(|at| match items.get(at).and_then(Option::as_ref) {
                Some(s) => {
                    let max = game.host.max_stack_size(s.item()).unwrap_or(1);
                    (game.stack(s).count, max)
                }
                None => (0, 1),
            })
            .collect();
        match rules::output_source(&info) {
            Some(at) => at,
            None => return false,
        }
    };
    if let Some((a, b)) = rules::to_front(source) {
        items.swap(a, b);
        changed = true;
    }
    let front = items
        .first()
        .and_then(Option::as_ref)
        .map(|s| game.stack(s));
    let took = match front {
        Some(stack) => Direction::ALL
            .into_iter()
            .any(|side| conduit::item_pass(game, pos, side, &stack)),
        None => false,
    };
    if took {
        if let Some(slot) = items.first_mut() {
            *slot = None;
        }
        changed = true;
    } else {
        router.powered = true;
        router.pulse = PULSE_TICKS;
        set_power(game, pos, true);
    }
    changed
}

pub struct Buffer;

#[mod_api::horizon_part]
impl BlockPart for Buffer {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, "powered") == Some("true") {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Buffer {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let k = key(game.level, pos);
        let known = routers().remove(&k);
        let mut router = match known {
            Some(router) => router,
            None => {
                if game.native_block_property(pos, "powered").as_deref() == Some("true") {
                    set_power(&mut game, pos, false);
                }
                Router::default()
            }
        };
        let override_mode = override_nbt(&event.entity.nbt);
        let changed = run(
            &mut game,
            pos,
            &mut event.entity.items,
            override_mode,
            &mut router,
        );
        routers().insert(k, router);
        *event.reply = if changed {
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let slots = (0..SLOTS)
            .map(|at| {
                Some([
                    SLOT_ORIGIN[0] + PITCH * (at % COLUMNS) as f32,
                    SLOT_ORIGIN[1] + PITCH * (at / COLUMNS) as f32,
                ])
            })
            .collect();
        Some(Screen {
            width: WINDOW[0],
            height: WINDOW[1],
            slots,
            inventory_x: PLAYER[0],
            inventory_y: PLAYER[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(event.draw, event.origin, PICTURE, WINDOW);
    }
}
