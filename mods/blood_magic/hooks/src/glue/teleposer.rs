use std::collections::HashMap;
use std::sync::OnceLock;

use blood_magic::teleposer::{self, TELEPOSER};
use blood_magic::world::{Class, Owner, Pos, View};
use mod_api::*;
use rekkit_hooks::game::seen;
use rekkit_hooks::{Game, bridge};

use super::{acts, config, network, ritual_items, screens};

const FOCI: [&str; 4] = [
    "blood_magic:teleposition_focus",
    "blood_magic:enhanced_teleposition_focus",
    "blood_magic:reinforced_teleposition_focus",
    "blood_magic:demonic_teleposition_focus",
];

static KEYS: OnceLock<[ItemKey; 4]> = OnceLock::new();

const SOUND: &str = "minecraft:entity.enderman.teleport";

const HEARD: i32 = 8;

const COOLDOWN: i32 = 150;

const WAITING: &str = "waiting";

fn link_of(stack: &ItemStack) -> Option<(Pos, String)> {
    let data = bridge::custom_data(stack);
    let coord = |key: &str| data.get(key)?.parse::<i32>().ok();
    Some((
        [coord("xCoord")?, coord("yCoord")?, coord("zCoord")?],
        data.get("dimensionId")?.clone(),
    ))
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(TELEPOSER);
    let entity = r
        .block_entity_type("teleposer")
        .blocks(&["teleposer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, TeleposerBlock) {
        log::error!("{TELEPOSER}: {error:?}");
    }

    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| vec![0]),
            inputs: vec![0],
            outputs: vec![0],
            menu: Some(screens::TELEPOSER_MENU.into()),
        },
    );

    let keys = FOCI.map(|focus| r.item_key(focus));
    for key in &keys {
        r.item_part(*key, ritual_items::Crystal);
    }
    let _ = KEYS.set(keys);
}

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(level) = teleposer::focus_level(&seen(host, event.stack).item) else {
        return;
    };
    let mut line = |text: String| event.lines.push((Text::literal(text), network::GREY));
    for text in teleposer::description(level) {
        line((*text).into());
    }
    if let Some(binding) = network::owner_of(event.stack) {
        line(format!("{}{}", network::CURRENT_OWNER, binding.name));
    }
    if let Some(([x, y, z], dimension)) = link_of(event.stack) {
        line(format!("Coords: {x}, {y}, {z}"));
        line(format!("Bound Dimension: {dimension}"));
    }
}

#[derive(Clone, Copy)]
struct End {
    level: LevelRef,
    pos: Pos,
}

impl End {

    fn cell(self, [i, k, j]: [i32; 3]) -> Pos {
        let [x, y, z] = self.pos;
        [x + i, y + 1 + k, z + j]
    }

    fn load(self, host: &mut dyn ServerHost, range: i32) {
        let [x, _, z] = self.pos;
        for cx in (x - range) >> 4..=(x + range) >> 4 {
            for cz in (z - range) >> 4..=(z + range) >> 4 {
                self.level.load_chunk(host, [cx, cz]);
            }
        }
    }

    fn block(self, host: &dyn ServerHost, pos: Pos) -> Option<String> {
        let state = self.level.block_state(host, pos)?;
        Some(state.block().id(host).to_string())
    }

    fn survey(self, host: &mut dyn ServerHost, range: i32, clamp: bool) -> (Vec<u32>, (i32, i32)) {
        let view = acts::view(host, self.level);
        let height = view.height();
        let top = clamp.then(|| f64::from(height.1) + 1.0);
        let (min, max) = teleposer::search_box(self.pos, range, top);
        let bodies = view
            .bodies(min, max)
            .into_iter()
            .filter(|b| matches!(b.class, Class::Player | Class::Mob))
            .map(|b| b.id)
            .collect();
        (bodies, height)
    }

    fn sound(self, host: &mut dyn ServerHost, at: [f64; 3]) {
        self.level
            .play_sound(host, SOUND, at, SoundSource::Blocks, 1.0, 1.0);
    }
}

fn allowed(host: &dyn ServerHost, owner: Owner, level: LevelRef, pos: Pos) -> bool {
    let Some(player) = host.player(owner.0) else {
        return true;
    };
    let here = player.dimension(host).map(|id| id.to_string());
    here.as_deref() != Some(level.dimension_id()) || player.may_interact(host, pos) != Some(false)
}

fn pulse(host: &mut dyn ServerHost, here: End, focus: &ItemStack) -> bool {
    let id = focus.item().id(&*host).to_string();
    let (Some(level), Some((pos, dimension)), Some(binding)) = (
        teleposer::focus_level(&id),
        link_of(focus),
        network::owner_of(focus),
    ) else {
        return true;
    };
    let owner = binding.owner;
    let far_level = if dimension == here.level.dimension_id() {
        here.level
    } else {

        match host.level(&dimension) {
            Some(level) => level,
            None => return true,
        }
    };
    let there = End {
        level: far_level,
        pos,
    };
    let across = there.level.dimension() != here.level.dimension();
    if !across && there.pos == here.pos {
        return true;
    }
    let range = teleposer::range(level);
    there.load(host, range);
    if there.block(&*host, there.pos).as_deref() != Some(TELEPOSER) {
        return true;
    }
    here.load(host, range);

    let (near, low_high) = here.survey(host, range, true);
    let (far, far_low_high) = there.survey(host, range, false);
    let damage = teleposer::damage(here.pos, there.pos);
    let cube = teleposer::cube(level);
    let bodies = i32::try_from(near.len() + far.len()).unwrap_or(i32::MAX);

    let Some(lp) = network::read(|net| net.lp(owner)) else {
        return true;
    };
    if lp < teleposer::price(damage, cube, bodies) {
        return true;
    }

    let now = here.level.game_time(&*host).unwrap_or(0);
    if !acts::with_budget(now, |budget| budget.spend_blocks(2 * cube.unsigned_abs())) {
        return false;
    }

    let blacklist = &config::get().teleposer_blacklist.blacklist;
    let inside = |(low, high): (i32, i32), pos: Pos| (low..=high).contains(&pos[1]);
    let mut moved: Vec<(LevelRef, Pos)> = Vec::new();
    let mut swaps = 0;
    for offset in teleposer::area(range) {
        let (a, b) = (here.cell(offset), there.cell(offset));

        if (!across && b == here.pos) || !inside(low_high, a) || !inside(far_low_high, b) {
            continue;
        }
        let (Some(first), Some(second)) = (here.block(&*host, a), there.block(&*host, b)) else {
            continue;
        };
        if !teleposer::swappable(&first, &second, blacklist)
            || !allowed(&*host, owner, here.level, a)
            || !allowed(&*host, owner, there.level, b)
        {
            continue;
        }

        let quiet = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
        if acts::swap_cells(host, (here.level, a), (there.level, b), quiet) {
            swaps += 1;
            moved.extend([(here.level, a), (there.level, b)]);
            if swaps <= HEARD {
                here.sound(host, a.map(|c| f64::from(c) + 0.5));
                there.sound(host, b.map(|c| f64::from(c) + 0.5));
            }
        }
    }
    settle(host, &moved);

    for body in near {
        carry(host, body, here, there, across);
    }
    for body in far {
        carry(host, body, there, here, across);
    }

    let bodies = if across { 0 } else { bodies };
    let _ = network::update(|net| net.syphon(owner, teleposer::price(damage, swaps, bodies)));
    true
}

fn settle(host: &mut dyn ServerHost, moved: &[(LevelRef, Pos)]) {
    const AROUND: [Pos; 7] = [
        [0, 0, 0],
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
    ];
    let mut seen = std::collections::HashSet::new();
    for &(level, [x, y, z]) in moved {
        for [dx, dy, dz] in AROUND {
            let pos = [x + dx, y + dy, z + dz];
            if !seen.insert((level.dimension(), pos)) || !level.is_loaded(&*host, pos) {
                continue;
            }
            let Some(old) = level.block_state(&*host, pos) else {
                continue;
            };
            let Some(new) = level.update_from_neighbour_shapes(host, pos) else {
                continue;
            };
            if new == old {
                continue;
            }
            let gone = new.block().id(&*host) == "minecraft:air";
            let mut game = Game::at(host, level);
            let drops = if gone {
                game.block_drops(pos)
            } else {
                Vec::new()
            };
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            if matches!(level.set_block(game.host, pos, new, flags), Ok(true)) {
                for stack in drops {
                    game.pop_resource(pos, stack);
                }
            }
        }
    }
    for &(level, pos) in moved {
        Game::at(host, level).native_update_signal_neighbors(pos);
    }
}

fn carry(host: &mut dyn ServerHost, body: u32, from: End, to: End, across: bool) {
    let Some(entity) = host.entity(body) else {
        return;
    };
    let Some(pos) = entity.position(&*host) else {
        return;
    };
    let at = teleposer::arrival(pos, from.pos, to.pos);
    if across {
        if entity.portal_cooldown(&*host).unwrap_or(0) > 0 {
            return;
        }

        entity.set_portal_cooldown(host, COOLDOWN);
        if let Some(mob) = host.mob(entity) {
            mob.set_persistence_required(host);
        }
    }
    let moved = entity.teleport_to_level(host, to.level.dimension_id(), at, None);
    if across && moved {
        from.sound(host, pos);
        to.sound(host, at);
    }
}

struct TeleposerBlock;

#[mod_api::horizon_part]
impl BlockPart for TeleposerBlock {

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let held = event.click.stack.as_ref()?;
        let name = host
            .player(event.click.player)
            .and_then(|p| p.name(&*host))
            .unwrap_or_default();
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.native_block(pos) != TELEPOSER {
            return None;
        }
        let item = game.item_id(held.item());
        if teleposer::focus_level(&item).is_none() {
            return game
                .open_menu(pos, player)
                .then_some(InteractionResult::Success);
        }
        let mut stack = (*held).clone();
        if !network::bind(&mut stack, &item, Owner(event.click.player), &name, true) {
            return None;
        }
        let [x, y, z] = pos;
        let entries = HashMap::from([
            ("xCoord".to_owned(), x.to_string()),
            ("yCoord".to_owned(), y.to_string()),
            ("zCoord".to_owned(), z.to_string()),
            (
                "dimensionId".to_owned(),
                game.level.dimension_id().to_string(),
            ),
        ]);
        bridge::set_custom_data(&mut stack, &entries, None);
        let now = game.stack(&stack);
        game.set_held(&now);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        if game.native_block(event.click.pos) != TELEPOSER {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TeleposerBlock {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(&screens::TELEPOSER))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(event.draw, event.origin, &screens::TELEPOSER);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(KEYS.get()?.contains(&event.stack.item()))
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        let Some(stack) = event.stack.clone() else {
            return Flow::Continue;
        };
        if teleposer::focus_level(&stack.item().id(&*host).to_string()).is_none() {

            return Flow::Cancel;
        }
        let held = event.entity.items.first().is_some_and(Option::is_some);
        if event.slot >= event.container_slots && !held {
            return Flow::Continue;
        }
        let Some(player) = host.acting_player() else {
            return Flow::Cancel;
        };
        let Some(slots) = player.inventory_slots(&*host) else {
            return Flow::Cancel;
        };
        let taken: Vec<u32> = slots.iter().map(|(slot, _)| *slot).collect();
        if let Some(slot) = teleposer::landing(&taken)
            && player.set_inventory_slot(host, slot, Some(stack)).is_ok()
        {
            *event.stack = None;
        }
        Flow::Cancel
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != TELEPOSER {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let before = event.entity.nbt.clone();
        let mut nbt = before.clone();
        let power = game.native_neighbor_signal(pos);
        let was = int(&nbt, "previousInput").unwrap_or(0);
        put_int(&mut nbt, "previousInput", power);

        if (was == 0 && power != 0) || int(&nbt, WAITING).is_some() {
            let focus = event.entity.items.first().cloned().flatten();
            let level = game.level;
            let done = focus.is_none_or(|focus| pulse(&mut *game.host, End { level, pos }, &focus));
            if done {
                nbt.remove(&WAITING.into());
            } else {
                put_int(&mut nbt, WAITING, 1);
            }
        }

        if nbt == before {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}
