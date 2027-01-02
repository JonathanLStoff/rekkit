use crate::camouflage;
use crate::fields::{self, Laid};
use crate::network;
use crate::options;
use crate::projector_screen;
use crate::security;
use crate::station;
use mod_api::*;
use mrfs::ID;
use mrfs::access::Right;
use mrfs::field::{Action, Cell, FieldKind, Projector as Machine, Queue, create_cost};
use mrfs::shape::{self, FieldOption, Setup, Shape};
use rekkit_core::side::Direction;
use rekkit_hooks::game::Stack;
use rekkit_hooks::machine;
use rekkit_hooks::{Entity, Game};
use std::collections::BTreeMap;
use std::sync::Mutex;

const NAME: &str = "projector";
const KEY: &str = "mrfs:active";
const SLOTS: usize = 13;
const LINK: usize = 0;
const SHAPE: usize = 1;
const OPTIONS: [usize; 3] = [2, 3, 4];
const DISTANCE: usize = 5;
const STRENGTH: usize = 6;
const FOCUS: [usize; 4] = [7, 8, 9, 10];
const CAMO: usize = 11;
const JAMMER_RANGE: u32 = 16;
const LINK_TARGET: usize = 12;
pub const BURNT: &str = "mrfs:burnt";

type Signature = (Shape, Setup, FieldKind, bool);

struct Run {
    machine: Machine,
    queue: Queue,
    sweep: Queue,
    sponge: Queue,
    planned: Vec<Cell>,
    signature: Option<Signature>,
    laid: u64,
    shown: bool,
    pos: Cell,
    dim: String,
    seen: i64,
    lost: bool,
}

static RUNS: Mutex<BTreeMap<i32, Run>> = Mutex::new(BTreeMap::new());

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    let id = format!("{ID}:{NAME}");
    let block = r.block_key(&id);
    let _ = r.block_entity_part(&entity, Part);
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
}

fn publish(game: &mut Game, pos: Cell, id: i32, signature: &Option<Signature>, fused: Option<u64>) {
    let owner = security::owner_of(game, pos);
    let cells: Vec<Cell> = signature.as_ref().map_or_else(Vec::new, |(s, st, _, _)| {
        let volume = shape::cells(*s, st);
        volume
            .surface
            .iter()
            .chain(volume.interior.iter())
            .map(|c| absolute(pos, c))
            .collect()
    });
    fields::guard(game, id, owner, fused, &cells);
}

fn stack_at(game: &Game, items: &[Option<ItemStack>], slot: usize) -> Option<Stack> {
    items.get(slot)?.as_ref().map(|s| game.stack(s))
}

fn count(game: &Game, items: &[Option<ItemStack>], slot: usize) -> u32 {
    stack_at(game, items, slot).map_or(0, |s| s.count)
}

fn shape_of(stack: &Stack) -> Option<Shape> {
    stack
        .item
        .strip_prefix(ID)?
        .strip_prefix(':')
        .and_then(Shape::from_item_id)
}

fn option_of(stack: &Stack) -> Option<FieldOption> {
    let name = stack.item.strip_prefix(ID)?.strip_prefix(':')?;
    Some(match name {
        "option_zapper" => FieldOption::Zapper,
        "option_subwater" => FieldOption::Sponge,
        "option_dome" => FieldOption::Dome,
        "option_cutter" => FieldOption::Breaker,
        "option_field_jammer" => FieldOption::Jammer,
        "option_field_fusion" => FieldOption::Fusion,
        "option_defence_station" => FieldOption::DefenceStation,
        "option_moob_ex" => FieldOption::MobDefence,
        "option_camouflage" => FieldOption::Camouflage,
        _ => return None,
    })
}

fn refused_by_source(option: FieldOption, item_source: bool) -> bool {
    item_source
        && matches!(
            option,
            FieldOption::DefenceStation | FieldOption::Fusion | FieldOption::Jammer
        )
}

fn eject(
    game: &mut Game,
    pos: Cell,
    items: &mut [Option<ItemStack>],
    shape: Option<Shape>,
    item_source: bool,
) {
    for slot in OPTIONS {
        let refused = items
            .get(slot)
            .and_then(Option::as_ref)
            .and_then(|s| option_of(&game.stack(s)))
            .is_some_and(|o| {
                !shape.is_some_and(|sh| sh.accepts(o)) || refused_by_source(o, item_source)
            });
        if refused && let Some(taken) = items[slot].take() {
            let stack = game.stack(&taken);
            game.pop_resource(pos, stack);
        }
    }
}

fn facing(game: &Game, pos: Cell) -> Direction {
    match game.native_block_property(pos, "facing").as_deref() {
        Some("down") => Direction::Down,
        Some("north") => Direction::North,
        Some("south") => Direction::South,
        Some("west") => Direction::West,
        Some("east") => Direction::East,
        _ => Direction::Up,
    }
}

fn kind_name(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Camouflage => "camouflage",
        FieldKind::Default => "default",
        FieldKind::Zapper => "zapper",
        FieldKind::Area => "area",
        FieldKind::Containment => "containment",
    }
}

fn absolute(pos: Cell, relative: &[i32; 3]) -> Cell {
    [
        pos[0] + relative[0],
        pos[1] + relative[1],
        pos[2] + relative[2],
    ]
}

pub fn burn(game: &mut Game, at: Cell) {
    let burnt = game
        .native_with_mod_block_entity(at, |o| machine::get::<bool>(&o.nbt, BURNT).unwrap_or(false));
    if burnt != Some(false) {
        return;
    }
    let items = game.item_slots(at);
    game.native_with_mod_block_entity(at, |o| machine::put(&mut o.nbt, BURNT, &true));
    for (slot, item) in items.into_iter().enumerate() {
        let Some(item) = item else {
            continue;
        };
        if !game.set_item_slot(at, slot as u32, None) {
            continue;
        }
        let stack = game.stack(&item);
        game.pop_resource(at, stack);
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let pos = event.pos;
    let now = game.game_time();
    let dim = fields::dimension(&game);
    if machine::get::<i32>(&event.entity.nbt, network::ID).unwrap_or(0) == 0 {
        let mut probe = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let fresh = network::id_of(&mut probe);
        machine::put(&mut event.entity.nbt, network::ID, &fresh);
        game.sync(pos);
    }
    let id = machine::get::<i32>(&event.entity.nbt, network::ID).unwrap_or(0);
    network::here(&game, pos, id, network::Kind::Projector);
    let shape = stack_at(&game, &event.entity.items, SHAPE).and_then(|s| shape_of(&s));
    let item_source =
        stack_at(&game, &event.entity.items, LINK).is_some_and(|s| network::is_power_card(&s.item));
    eject(&mut game, pos, &mut event.entity.items, shape, item_source);
    let items = &event.entity.items;
    let options: Vec<FieldOption> = OPTIONS
        .iter()
        .filter_map(|&i| stack_at(&game, items, i))
        .filter_map(|s| option_of(&s))
        .filter(|o| shape.is_some_and(|sh| sh.accepts(*o)))
        .filter(|o| {
            !(item_source
                && matches!(
                    o,
                    FieldOption::DefenceStation | FieldOption::Fusion | FieldOption::Jammer
                ))
        })
        .collect();
    let has = |o: FieldOption| options.contains(&o);
    let mut setup = Setup {
        distance: count(&game, items, DISTANCE),
        strength: count(&game, items, STRENGTH),
        up: count(&game, items, FOCUS[0]),
        down: count(&game, items, FOCUS[1]),
        right: count(&game, items, FOCUS[2]),
        left: count(&game, items, FOCUS[3]),
        facing: facing(&game, pos),
        dome: has(FieldOption::Dome),
    };
    if let Some(sh) = shape {
        if !sh.supports_distance() {
            setup.distance = 0;
        }
        if !sh.supports_strength() {
            setup.strength = 0;
        }
        if !sh.supports_focus() {
            setup.up = 0;
            setup.down = 0;
            setup.right = 0;
            setup.left = 0;
        }
    }
    let look = if has(FieldOption::Camouflage) && !has(FieldOption::Zapper) {
        stack_at(&game, items, CAMO).and_then(|s| camouflage::look_of(&game, &s.item))
    } else {
        None
    };
    let kind = if look.is_some() {
        FieldKind::Camouflage
    } else if has(FieldOption::Zapper) {
        FieldKind::Zapper
    } else if shape == Some(Shape::Containment) {
        FieldKind::Containment
    } else {
        FieldKind::Default
    };
    let link = stack_at(&game, items, LINK).and_then(|s| network::card_target(&s));
    let fused = if has(FieldOption::Fusion) {
        link.map(|t| t as u64)
    } else {
        None
    };
    let infinite = stack_at(&game, items, LINK).is_some_and(|s| s.item == network::INFINITE_CARD);
    let power = link.and_then(|t| network::power(&mut game, pos, t));
    let stored = if infinite {
        network::INFINITE_FE
    } else {
        power.map_or(0, |p| p.0)
    };
    let persisted = machine::get::<bool>(&event.entity.nbt, KEY).unwrap_or(false);
    let signature = shape.map(|s| (s, setup, kind, has(FieldOption::Sponge)));
    let manual = machine::get::<bool>(&event.entity.nbt, projector_screen::MANUAL).unwrap_or(false);
    let switch_on = manual || game.native_neighbor_signal(pos) > 0;

    let mut run = {
        let Ok(mut runs) = RUNS.lock() else {
            return;
        };
        runs.remove(&id).unwrap_or_else(|| {
            let mut machine = Machine::new(kind);
            machine.active = persisted;
            Run {
                machine,
                queue: Queue::standard(),
                sweep: Queue::standard(),
                sponge: Queue::standard(),
                planned: Vec::new(),
                signature: None,
                laid: 0,
                shown: false,
                pos,
                dim: String::new(),
                seen: now,
                lost: false,
            }
        })
    };
    run.machine.kind = kind;
    run.machine.has_shape = shape.is_some();
    run.machine.has_source = link.is_some() || infinite;
    run.machine.burnout = machine::get::<bool>(&event.entity.nbt, BURNT).unwrap_or(false);
    run.machine.switch_on = switch_on;
    run.pos = pos;
    run.dim = dim;
    run.seen = now;
    run.lost = false;

    if run.signature != signature {
        if run.machine.active && !run.planned.is_empty() {
            let old = run.planned.clone();
            for c in fields::release(&game, id, &old) {
                run.sweep.push(c);
            }
            run.laid = 0;
        }
        run.queue.clear();
        run.sponge.clear();
        run.planned = match signature {
            Some((s, st, _, sponge)) => {
                let cells = shape::cells(s, &st);
                if sponge {
                    for c in &cells.interior {
                        run.sponge.push(absolute(pos, c));
                    }
                }
                cells.surface.iter().map(|c| absolute(pos, c)).collect()
            }
            None => Vec::new(),
        };
        if run.machine.active {
            publish(&mut game, pos, id, &signature, fused);
        }
        run.signature = signature;
        run.machine.planned = run.planned.len() as u64;
        if run.machine.active {
            for c in &run.planned {
                run.queue.push(*c);
            }
        }
    }

    let mut action = run.machine.tick(stored, run.laid);
    let short = match (&action, link) {
        (Action::Upkeep(cost), Some(source)) => {
            network::take(&mut game, pos, source, *cost) < *cost
        }
        _ => false,
    };
    if short {
        run.machine.active = false;
        action = Action::Stop;
    }
    match action {
        Action::Start => {
            run.queue.clear();
            for c in &run.planned {
                run.queue.push(*c);
            }
            if has(FieldOption::Jammer) {
                fields::set_jammer(&game, id, pos, JAMMER_RANGE, true);
            }
        }
        Action::Stop => {
            for c in fields::release(&game, id, &run.planned) {
                run.sweep.push(c);
            }
            run.queue.clear();
            run.sponge.clear();
            run.laid = 0;
            fields::set_jammer(&game, id, pos, JAMMER_RANGE, false);
        }
        Action::Upkeep(_) => {
            let settled = run.queue.is_empty();
            let mut standing = 0;
            for c in &run.planned {
                let owner = fields::owner(&game, *c);
                let placed = fields::is_field(&game.native_block(*c));
                if placed && owner == Some(id) {
                    standing += 1;
                }
                if settled
                    && owner.is_none_or(|owner| owner == id)
                    && (!placed || camouflage::look(&game, *c) != look)
                {
                    run.queue.push(*c);
                }
            }
            run.laid = standing;
        }
        Action::Idle => {}
    }

    for c in run.sweep.take_tick() {
        if run.machine.active && run.planned.contains(&c) {
            continue;
        }
        fields::remove(&mut game, c);
    }
    if run.machine.active {
        if has(FieldOption::Jammer) {
            for other in fields::overlapping(&game, id, pos, JAMMER_RANGE) {
                let Some(at) = network::find(&game, other) else {
                    continue;
                };
                let theirs = stack_at(&game, &game.item_slots(at), LINK)
                    .and_then(|s| network::card_target(&s));
                if theirs.is_none() || theirs != link {
                    burn(&mut game, at);
                }
            }
        }
        let batch = run.queue.take_tick();
        let beings = fields::occupied(&game, &batch);
        for (index, c) in batch.iter().copied().enumerate() {
            if beings.contains(&c) {
                run.queue.push(c);
                continue;
            }
            let fresh = !fields::is_field(&game.native_block(c));
            let cost = create_cost(kind, 1);
            let mut charged = 0;
            if let (true, Some(source)) = (fresh, link) {
                charged = network::take(&mut game, pos, source, cost);
                if charged < cost {
                    network::give(&mut game, pos, source, charged);
                    for rest in &batch[index..] {
                        run.queue.push(*rest);
                    }
                    break;
                }
            }
            match fields::lay(
                &mut game,
                id,
                c,
                kind_name(kind),
                has(FieldOption::Breaker).then_some(matches!(
                    shape,
                    Some(Shape::Wall | Shape::Deflector | Shape::DiagonalWall)
                )),
                fused,
                look.as_deref(),
            ) {
                Laid::Placed | Laid::Adopted => run.laid += 1,
                Laid::Refused => {
                    if let Some(source) = link {
                        network::give(&mut game, pos, source, charged);
                    }
                }
            }
        }
        for c in run.sponge.take_tick() {
            fields::clear_replaceable(&mut game, c);
        }
        if now % options::PERIOD == 0 {
            if has(FieldOption::DefenceStation) {
                options::defence_station(&mut game, id, pos, &run.planned);
            }
            if has(FieldOption::MobDefence) {
                options::mob_defence(&mut game, pos, link, &run.planned);
            }
        }
    }

    let active = run.machine.active;
    if active != run.shown {
        run.shown = active;
        fields::mark(&game, id, active);
        if active {
            publish(&mut game, pos, id, &signature, fused);
        } else {
            fields::guard(&game, id, None, None, &[]);
        }
        game.native_set_block_property(pos, "active", if active { "true" } else { "false" });
    }
    let linked = link.and_then(|t| network::find(&game, t)).map_or(0, |at| {
        projector_screen::linked_code(&game.native_block(at))
    });
    let state = if active {
        1
    } else if link.is_none() {
        2
    } else {
        0
    };
    let shown = |value: u64| i32::try_from(network::to_i64(value)).unwrap_or(i32::MAX);
    event.entity.data = vec![
        shown(stored),
        shown(power.map_or(0, |p| p.1)),
        state,
        i32::from(manual),
        linked,
        i32::try_from(network::int(&event.entity.nbt, "mrfs:access")).unwrap_or(0),
    ];
    if active != persisted {
        machine::put(&mut event.entity.nbt, KEY, &active);
        game.sync(pos);
    }
    let mut runs = RUNS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(other) = runs.get_mut(&id) {
        loop {
            let batch = run.sweep.take_tick();
            if batch.is_empty() {
                break;
            }
            for c in batch {
                other.sweep.push(c);
            }
        }
        for c in &run.planned {
            other.sweep.push(*c);
        }
    } else {
        runs.insert(id, run);
    }
}

const LOST_AFTER: i64 = 40;

pub fn server_tick(host: &mut dyn ServerHost) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let now = game.game_time();
    fields::sweep_orphans(&mut game, now);
    let dim = fields::dimension(&game);
    let mut removals = Vec::new();
    {
        let Ok(mut runs) = RUNS.lock() else {
            return;
        };
        let mut done = Vec::new();
        for (id, run) in runs.iter_mut() {
            if run.dim != dim {
                continue;
            }
            if !run.lost && now - run.seen >= LOST_AFTER {
                run.lost = true;
                run.machine.active = false;
                for c in fields::release(&game, *id, &run.planned) {
                    run.sweep.push(c);
                }
                run.queue.clear();
                run.sponge.clear();
                run.laid = 0;
                fields::set_jammer(&game, *id, run.pos, JAMMER_RANGE, false);
                fields::guard(&game, *id, None, None, &[]);
            }
            if run.lost {
                let batch = run.sweep.take_tick();
                if batch.is_empty() {
                    done.push(*id);
                }
                removals.extend(batch);
            }
        }
        for id in done {
            runs.remove(&id);
        }
    }
    for c in removals {
        fields::remove(&mut game, c);
    }
}

pub fn clear() {
    if let Ok(mut runs) = RUNS.lock() {
        runs.clear();
    }
    fields::clear();
}

struct Part;

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        station::attach_link(host, event.click, LINK_TARGET)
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

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        projector_screen::button(host, event);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(projector_screen::screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        projector_screen::draw(event);
    }
}
