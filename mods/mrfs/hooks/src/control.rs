use crate::network;
use crate::security;
use crate::station;
use mod_api::*;
use mrfs::ID;
use mrfs::access::Right;
use rekkit_hooks::machine;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game};

const NAME: &str = "control_system";
const TEXTURE: &str = "mrfs:gui/control_system";
const SIZE: [f32; 2] = [256.0, 216.0];
const SLOTS: usize = 32;
const CARD_SLOT: usize = 0;
const LINK_SLOT: usize = 1;
const HIDDEN: [usize; 2] = [2, 3];
const MODE: &str = "mrfs:control_mode";
const MODE_BUTTON: i32 = 100;
const MODES: i64 = 2;
const PERIOD: i64 = 20;
const LABEL: u32 = 0x404040;
const NAMES: [&str; 7] = [
    "capacitor",
    "extractor",
    "converter",
    "projector",
    "defence_station",
    "security_station",
    "control_system",
];
const STATUS: [&str; 3] = ["Not linked", "In range", "Out of range"];

pub const BUTTON_RECT: [f32; 4] = [8.0, 104.0, 100.0, 16.0];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    let id = format!("{ID}:{NAME}");
    let block = r.block_key(&id);
    let _ = r.block_entity_part(&entity, Part);
    let usable = || {
        (0..SLOTS)
            .filter(|at| !HIDDEN.contains(at))
            .collect::<Vec<_>>()
    };
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(id.as_str().into()),
            inputs: usable(),
            outputs: usable(),
            faces: std::array::from_fn(|_| usable()),
        },
    );
}

fn screen() -> Screen {
    let mut slots = vec![Some([236.0, 4.0]), Some([203.0, 30.0]), None, None];
    slots.extend((4..SLOTS).map(|at| Some(grid(at - 4))));
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots,
        inventory_x: 8.0,
        inventory_y: 134.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn grid(index: usize) -> [f32; 2] {
    [
        120.0 + 18.0 * (index % 7) as f32,
        50.0 + 18.0 * (index / 7) as f32,
    ]
}

fn station(game: &Game, items: &[Option<ItemStack>]) -> i32 {
    link(game, items, CARD_SLOT).unwrap_or(0)
}

fn link(game: &Game, items: &[Option<ItemStack>], slot: usize) -> Option<i32> {
    let stack = items.get(slot)?.as_ref()?;
    network::card_target(&game.stack(stack))
}

fn name_index(block: &str) -> i32 {
    block
        .strip_prefix("mrfs:")
        .and_then(|name| NAMES.iter().position(|known| *known == name))
        .and_then(|at| i32::try_from(at + 1).ok())
        .unwrap_or(0)
}

fn percent(stored: u64, capacity: u64) -> i32 {
    if capacity == 0 {
        return 0;
    }
    i32::try_from(stored.saturating_mul(100) / capacity)
        .unwrap_or(100)
        .min(100)
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.game_time() % PERIOD != 0 {
        return;
    }
    let pos = event.pos;
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    let mode = network::int(&entity.nbt, MODE);
    let secured = i32::from(station(&game, &entity.items) != 0);
    let mut data = vec![0, 0, 0, i32::try_from(mode).unwrap_or(0), secured];
    if let Some(id) = link(&game, &entity.items, LINK_SLOT)
        && let Some(remote) = network::find(&game, id)
    {
        data[1] = name_index(&game.native_block(remote));
        match network::power(&mut game, pos, id) {
            Some((stored, capacity)) => {
                data[0] = percent(stored, capacity);
                data[2] = 1;
            }
            None => data[2] = 2,
        }
    }
    entity.data = data;
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

fn button(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    if event.context.id != MODE_BUTTON {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let id = station(&game, &event.entity.items);
    if !security::may_at(
        &mut game,
        event.context.pos,
        id,
        event.context.player,
        Right::Ucs,
    ) {
        return;
    }
    let next = (network::int(&event.entity.nbt, MODE) + 1) % MODES;
    machine::put(&mut event.entity.nbt, MODE, &next);
}

fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
    let remote = usize::try_from(at(1) - 1)
        .ok()
        .and_then(|index| NAMES.get(index))
        .copied()
        .unwrap_or("-");
    let status = STATUS[usize::try_from(at(2)).unwrap_or(0).min(2)];
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.title("MFFS Control System", SIZE[0], 6.0);
    page.text(&format!("Name: {remote}"), [8.0, 26.0], LABEL);
    page.text(&format!("Status: {status}"), [8.0, 40.0], LABEL);
    let link_state = if at(4) == 1 { "linked" } else { "not linked" };
    page.text(&format!("Security: {link_state}"), [8.0, 68.0], LABEL);
    if at(3) == 1 {
        page.text(&format!("Power left: {} %", at(0)), [8.0, 54.0], LABEL);
        page.button(BUTTON_RECT, "Page: Power");
    } else {
        page.button(BUTTON_RECT, "Page: Remote");
    }
}

struct Part;

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        station::attach_link(host, event.click, CARD_SLOT)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let open = security::opens(&mut game, event.click.pos, event.click.player, Right::Ucs);
        security::refuse(&mut game, open)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Part {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        button(host, event);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(event);
    }
}
