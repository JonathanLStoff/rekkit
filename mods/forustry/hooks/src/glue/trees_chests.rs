use super::facing_toward;
use super::machines::{PipeRules, pipe_items};
use fo::research::Root;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::Page;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

const CHESTS: [(&str, Root); 3] = [
    ("apiarist_chest", Root::Bees),
    ("arboriculture_chest", Root::Trees),
    ("lepidopterist_chest", Root::Butterflies),
];
const SHEET: &str = "forustry:gui/apiaristinventory";
const SIZE: [f32; 2] = [196.0, 202.0];
const SLOTS: usize = 125;
const PAGES: i32 = 5;

const AWAY: f32 = -10000.0;
const BUTTONS: [[f32; 4]; 2] = [[99.0, 7.0, 12.0, 12.0], [180.0, 7.0, 12.0, 12.0]];

static PAGE: AtomicI32 = AtomicI32::new(0);

static TURNING: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar) {
    for (name, root) in CHESTS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let id = format!("forustry:{name}");
        let block = r.block_key(&id);
        if let Err(error) = r.block_entity_part(&entity, Chest { block }) {
            log::error!("forustry:{name}: {error:?}");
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
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            pipe_items(Kept(root), host, at)
        });
        r.menu_part(&id, Kept(root));
    }
}

struct Kept(Root);

#[mod_api::horizon_part]
impl MenuPart for Kept {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let id = event.stack.item().id(host).to_string();
            event.may_place &= self.0.holds(&id);
        }
    }
}

impl PipeRules for Kept {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, _: usize, item: ItemKey) -> bool {
        self.0.holds(&Game::at(host, at.level).item_id(item))
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, _: usize, _: ItemKey) -> bool {
        true
    }
}

struct Chest {
    block: BlockKey,
}

static LIDS: Mutex<BTreeMap<[i32; 3], (f32, f64)>> = Mutex::new(BTreeMap::new());

const CLOSING: i32 = 10;

fn property<'a>(state: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = state.split_once(name)?;
    rest.strip_prefix('=')?.split([',', ']']).next()
}

pub fn lid(host: &mut dyn ServerHost, event: &ModContainerViewersEvent<'_>) {
    let (sound, lid) = match (event.previous, event.viewers) {
        (0, now) if now > 0 => ("minecraft:block.chest.open", "open"),
        (before, 0) if before > 0 => ("minecraft:block.chest.close", "closing"),
        _ => return,
    };
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let mut game = Game::at(host, level);
    let block = game.native_block(event.pos);
    let ours = block.strip_prefix("forustry:");
    if TURNING.load(Ordering::Relaxed)
        || !ours.is_some_and(|name| CHESTS.iter().any(|(own, _)| *own == name))
    {
        return;
    }
    let at = event.pos.map(|v| f64::from(v) + 0.5);
    game.play_sound(sound, at, 0.5, 1.0);
    game.native_set_block_property(event.pos, "lid", lid);
}

fn open(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128) -> bool {
    let Some(player) = host.player(uuid) else {
        return false;
    };
    Game::new(host).is_some_and(|game| game.with_player(uuid, None).open_menu(pos, player))
}

#[mod_api::horizon_part]
impl BlockPart for Chest {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        if level.state_property(event.state, "lid") == Some("closing") {
            let BlockPos { x, y, z } = event.pos;
            level.schedule_block_tick([x, y, z], self.block, CLOSING);
        }
        Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let states = level.block_states();
        let shut = (level.state_property(event.state, "lid") == Some("closing"))
            .then(|| event.state.with(&states, "lid", "shut").ok())
            .flatten();
        if let Some(shut) = shut {
            level.set_block(
                [x, y, z],
                shut,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        Flow::Continue
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let states = level.block_states();
        Some(Some(event.state.with(&states, "facing", facing).ok()?))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let (pos, uuid) = (event.click.pos, event.click.player);
        if Game::new(host)?.with_player(uuid, None).is_sneaking() || !open(host, pos, uuid) {
            return Some(InteractionResult::Pass);
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Chest {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        let lid = property(&state, "lid").unwrap_or("shut");
        let Ok(mut lids) = LIDS.lock() else { return };
        if lid == "shut" {
            lids.remove(&event.pos);
            return;
        }
        let now = event.draw.animation_time();
        let (open, drawn) = lids.entry(event.pos).or_insert((0.0, now));
        let step = 0.1 * (now - *drawn).max(0.0) as f32;
        let step = if lid == "open" { step } else { -step };
        (*open, *drawn) = ((*open + step).clamp(0.0, 1.0), now);
        let left = 1.0 - *open;
        let turn = match property(&state, "facing") {
            Some("north") => 180.0,
            Some("west") => -90.0,
            Some("east") => 90.0,
            _ => 0.0,
        };
        let Some(block) = host.block_key(event.block) else {
            return;
        };
        event.draw.push();
        event.draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5; 3]);
        let back = [0.5, 9.0 / 16.0, 1.0 / 16.0];
        let angle = -90.0 * (1.0 - left * left * left);
        event.draw.rotate_about([1.0, 0.0, 0.0], angle, back);
        event
            .draw
            .block(block, &[("facing", "south"), ("lid", "alone")]);
        event.draw.pop();
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let page = PAGE.load(Ordering::Relaxed) as usize;
        let place = |at: usize| {
            let (column, row) = (at % 5, at % 25 / 5);
            Some(if at / 25 == page {
                [100.0 + 18.0 * column as f32, 21.0 + 18.0 * row as f32]
            } else {
                [AWAY, AWAY]
            })
        };
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: (0..SLOTS).map(place).collect(),
            inventory_x: 18.0,
            inventory_y: 120.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let [x, y] = event.at;
        let button = BUTTONS.iter().position(|&[left, top, w, h]| {
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        })?;
        let page = PAGE.load(Ordering::Relaxed);
        let next = if button == 0 { page - 1 } else { page + 1 };
        if !(0..PAGES).contains(&next) {
            return None;
        }
        PAGE.store(next, Ordering::Relaxed);
        Some(next)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if (0..PAGES).contains(&event.context.id) {
            TURNING.store(true, Ordering::Relaxed);
            open(host, event.context.pos, event.context.player);
            TURNING.store(false, Ordering::Relaxed);
        }
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, SHEET, SIZE);
        let header = format!("Page {}/{PAGES}", PAGE.load(Ordering::Relaxed) + 1);
        page.text(&header, [122.0, 10.0], 0xFF40_4040);
        page.button(BUTTONS[0], "<");
        page.button(BUTTONS[1], ">");
    }
}
