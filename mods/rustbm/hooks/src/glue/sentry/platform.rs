use crate::glue::machine;
use mod_api::*;
use rekkit_hooks::Game;

use super::console::CONSOLE;
use super::screens;

const TYPE: &str = "turret_platform";

const RAILGUN_JOULES: f64 = 3_000_000.0;
const GUN_JOULES: f64 = 10.0;
pub const GUN: &str = "rustbm:gun_turret";
pub const RAILGUN: &str = "rustbm:railgun";

pub const USER: i32 = 2;
const OWNER: i32 = 4;

pub fn level(nbt: &Compound, name: &str) -> i32 {
    let Some(Tag::List(users)) = nbt.get(&"Users".into()) else {
        return 0;
    };
    users
        .iter()
        .find_map(|user| match user {
            Tag::Compound(user)
                if matches!(user.get(&"username".into()), Some(Tag::String(saved))
                    if saved.to_string_lossy().eq_ignore_ascii_case(name)) =>
            {
                Some(machine::int(user, "ID"))
            }
            _ => None,
        })
        .unwrap_or(0)
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(TYPE).blocks(&[TYPE]).build();
    if let Err(error) = r.block_entity_part(&entity, Platform) {
        log::error!("rustbm:{TYPE}: {error:?}");
    }
    machine::joins_sized(r, &entity, capacity, max_packet);
    machine::container(r, TYPE, 16, 12, Some(TYPE));
}

pub fn store_of(turret: &str) -> f64 {
    match turret {
        GUN => GUN_JOULES,
        RAILGUN => RAILGUN_JOULES,
        _ => 0.0,
    }
}

fn capacity(host: &mut dyn ServerHost, at: &BlockSide) -> f64 {
    let game = Game::at(host, at.level);
    store_of(&game.native_block([at.pos[0], at.pos[1] + 1, at.pos[2]]))
}

fn max_packet(host: &mut dyn ServerHost, at: &BlockSide) -> Option<i32> {
    let game = Game::at(host, at.level);
    let turret = game.native_block([at.pos[0], at.pos[1] + 1, at.pos[2]]);
    match &*turret {
        GUN => Some(32),
        RAILGUN => Some(128),
        _ => None,
    }
}

struct Platform;

#[mod_api::horizon_part]
impl BlockPart for Platform {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event
            .click
            .stack
            .map(|stack| stack.item().id(&*host).to_string());
        if matches!(held.as_deref(), Some(GUN | RAILGUN)) && event.click.hit.face == [0, 1, 0] {
            return Some(InteractionResult::Pass);
        }
        screens::open(
            host,
            event.click.pos,
            event.click.player,
            screens::AMMUNITION,
        );
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        screens::open(
            host,
            event.click.pos,
            event.click.player,
            screens::AMMUNITION,
        );
        Some(InteractionResult::Success)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(name) = event.placer.and_then(|placer| placer.name(&*host)) else {
            return;
        };
        let mut user = Compound::default();
        user.insert("username".into(), Tag::String(name.as_str().into()));
        user.insert("ID".into(), Tag::Int(OWNER));
        let mut game = Game::at(host, event.level);
        let _ = game.native_with_mod_block_entity(event.pos, |board| {
            board
                .nbt
                .insert("Users".into(), Tag::List(vec![Tag::Compound(user)]));
        });
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Platform {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::ammunition_screen())
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw_ammunition(host, event);
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        screens::tab_at(event.at).map(|tab| tab as i32)
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        event.lines.extend(screens::tab_name(event.at));
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let context = &event.context;
        screens::open_tab(host, context.pos, context.player, context.id);
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let mut game = Game::at(host, event.level);
        let _ = game.native_with_mod_block_entity(event.pos, |board| {
            board.nbt.remove(&CONSOLE.into());
        });
    }
}
