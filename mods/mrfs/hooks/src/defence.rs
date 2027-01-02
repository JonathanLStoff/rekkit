use crate::network;
use crate::security;
use crate::station;
use mod_api::*;
use mrfs::ID;
use mrfs::access::Right;
use mrfs::defence::{self, Action, Scan};
use rekkit_hooks::machine;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game};

const NAME: &str = "defence_station";
const DAMAGE: &str = "mrfs:area_defence";
const ACTIVE: &str = "mrfs:active";
const LINK: &str = "mrfs:link";
const SECURITY_SLOT: usize = 1;
const MODE: &str = "mrfs:defence_mode";
const SCAN: &str = "mrfs:defence_scan";
const SCAN_BUTTON: i32 = 100;
const MODE_BUTTON: i32 = 101;
const KILL_DAMAGE: f32 = 1000.0;
const PERIOD: i64 = 20;
const PICTURE: &str = "mrfs:gui/defence_station";
const WARNING: &str = "Warning: you are not authorized in this area.";
const WARNED: &str = "mrfs:warned";

#[derive(Clone, Copy)]
struct Post {
    pos: [i32; 3],
    station: i32,
    source: i32,
    action: Action,
    scan: Scan,
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    let id = format!("{ID}:{NAME}");
    let block = r.block_key(&id);
    let _ = r.block_entity_part(&entity, Part);
    let all = || (0..defence::SLOTS).collect::<Vec<_>>();
    r.block_container(
        &block,
        ModContainer {
            slots: defence::SLOTS,
            menu: Some(id.as_str().into()),
            inputs: all(),
            outputs: all(),
            faces: std::array::from_fn(|_| all()),
        },
    );
}

fn slot_at(at: usize) -> Option<[f32; 2]> {
    match at {
        0 => Some([13.0, 27.0]),
        1 => Some([97.0, 27.0]),
        2 => Some([14.0, 51.0]),
        3 => Some([14.0, 88.0]),
        5..=12 => Some(grid(at - 5, 26.0)),
        15..=22 => Some(grid(at - 15, 98.0)),
        _ => None,
    }
}

fn grid(index: usize, top: f32) -> [f32; 2] {
    [
        176.0 + 18.0 * (index % 4) as f32,
        top + 18.0 * (index / 4) as f32,
    ]
}

fn free_storage(entity: &Entity) -> Option<usize> {
    defence::STORAGE
        .into_iter()
        .find(|at| entity.items.get(*at).is_some_and(Option::is_none))
}

fn pay(game: &mut Game, pos: [i32; 3], source: i32, cost: u64) -> bool {
    match network::power(game, pos, source) {
        Some((stored, _)) if stored >= cost => {
            network::take(game, pos, source, cost);
            true
        }
        _ => false,
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let pos = event.pos;
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    let id = network::id_of(&mut entity);
    let active = game.native_neighbor_signal(pos) > 0;
    let link = machine::get::<i32>(&entity.nbt, LINK).filter(|t| *t != 0 && *t != id);
    let station = security::linked_in(&entity.items).and_then(|s| i32::try_from(s).ok());
    if active
        && game.game_time() % PERIOD == 0
        && let Some(source) = link
        && let Some(station) = station
    {
        let post = Post {
            pos,
            station,
            source,
            action: Action::from_index(network::int(&entity.nbt, MODE)),
            scan: Scan::from_index(network::int(&entity.nbt, SCAN)),
        };
        sweep(&mut game, post, &mut entity);
    }
    machine::put(&mut entity.nbt, ACTIVE, &active);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

fn sweep(game: &mut Game, post: Post, entity: &mut Entity) {
    let [x, y, z] = post.pos;
    let r = defence::RANGE;
    let lo = [x - r, y - r, z - r].map(f64::from);
    let hi = [x + r + 1, y + r + 1, z + r + 1].map(f64::from);
    let Some(found) = game.level.entities_in(&*game.host, lo, hi) else {
        return;
    };
    let mut warned: Vec<String> = machine::get(&entity.nbt, WARNED).unwrap_or_default();
    let mut present = Vec::new();
    for mob in found {
        let Some(living) = game.host.living(mob) else {
            continue;
        };
        match living.player(&*game.host) {
            Some(player) => {
                present.push(player.uuid().to_string());
                guard(game, post, entity, &mut warned, player)
            }
            None => strike(game, post, mob),
        }
    }
    warned.retain(|who| present.contains(who));
    machine::put(&mut entity.nbt, WARNED, &warned);
}

fn guard(
    game: &mut Game,
    post: Post,
    entity: &mut Entity,
    warned: &mut Vec<String>,
    player: PlayerRef,
) {
    let uuid = player.uuid();
    if player.is_creative(&*game.host) == Some(true)
        || player.is_spectator(&*game.host) == Some(true)
        || security::may(game, post.station, uuid, Right::Sr)
    {
        return;
    }
    match post.action {
        Action::Inform => warn(game, warned, uuid),
        Action::Expel => {
            warn(game, warned, uuid);
            player
                .entity()
                .hurt(game.host, DAMAGE, defence::EXPEL_DAMAGE, None, None);
        }
        Action::Search => seize(game, post, entity, uuid),
        Action::KillAny => {
            if pay(game, post.pos, post.source, defence::KILL_COST) {
                player
                    .entity()
                    .hurt(game.host, DAMAGE, KILL_DAMAGE, None, None);
            }
        }
        Action::KillHostile | Action::KillFriendly => {}
    }
}

fn warn(game: &mut Game, warned: &mut Vec<String>, uuid: u128) {
    let key = uuid.to_string();
    if warned.contains(&key) {
        return;
    }
    warned.push(key);
    let mut at = Game::at(&mut *game.host, game.level).with_player(uuid, None);
    at.native_chat(WARNING);
}

fn seize(game: &mut Game, post: Post, entity: &mut Entity, uuid: u128) {
    let Some(player) = game.host.player(uuid) else {
        return;
    };
    let Some(slots) = player.inventory_slots(&*game.host) else {
        return;
    };
    for (slot, stack) in slots {
        let Ok(index) = usize::try_from(slot) else {
            continue;
        };
        let item = game.stack(&stack).item;
        let listed = defence::LIST.into_iter().any(|at| {
            entity
                .items
                .get(at)
                .and_then(Option::as_ref)
                .is_some_and(|kept| game.stack(kept).item == item)
        });
        if !post.scan.seizes(listed) {
            continue;
        }
        if !pay(game, post.pos, post.source, defence::SEIZE_COST) {
            return;
        }
        let mut taking = Game::at(&mut *game.host, game.level).with_player(uuid, None);
        taking.set_slot(index, None);
        match free_storage(entity) {
            Some(room) => {
                if let Some(place) = entity.items.get_mut(room) {
                    *place = Some(stack);
                }
            }
            None => {
                let drop = game.stack(&stack);
                game.pop_resource(post.pos, drop);
            }
        }
    }
}

fn strike(game: &mut Game, post: Post, mob: EntityRef) {
    let Some(living) = game.host.living(mob) else {
        return;
    };
    if living.owner(&*game.host).is_some() {
        return;
    }
    let Some(kind) = mob.kind(&*game.host).map(|k| k.id(&*game.host)) else {
        return;
    };
    if !defence::targets(post.action, defence::class(&kind)) {
        return;
    }
    if pay(game, post.pos, post.source, defence::KILL_COST) {
        mob.hurt(game.host, DAMAGE, KILL_DAMAGE, None, None);
    }
}

fn button(event: &mut MenuButtonEvent<'_>) {
    let entity = &mut *event.entity;
    if machine::get::<bool>(&entity.nbt, ACTIVE).unwrap_or(false) {
        return;
    }
    match event.context.id {
        SCAN_BUTTON => {
            let scan = Scan::from_index(network::int(&entity.nbt, SCAN));
            let next = if scan == Scan::Banned {
                Scan::Allowed
            } else {
                Scan::Banned
            };
            machine::put(&mut entity.nbt, SCAN, &next.index());
        }
        MODE_BUTTON => {
            let next = Action::from_index(network::int(&entity.nbt, MODE)).next();
            machine::put(&mut entity.nbt, MODE, &next.index());
        }
        _ => {}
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
        station::attach_link(host, event.click, SECURITY_SLOT)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let open = security::opens(&mut game, event.click.pos, event.click.player, Right::Eb);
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

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        button(event);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 256.0,
            height: 216.0,
            slots: (0..defence::SLOTS).map(slot_at).collect(),
            inventory_x: 8.0,
            inventory_y: 134.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(event.draw, event.origin, PICTURE, [256.0, 216.0]);
    }
}
