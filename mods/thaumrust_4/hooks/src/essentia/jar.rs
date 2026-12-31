use super::{
    JAR_VOID, JAR_WARDED, LABEL, PHIAL_AMOUNT, PHIAL_EMPTY, PHIAL_FULL, UP, Vessel, add, cancel,
    load_jar, save_jar, take, tube, vessel,
};
use crate::stack;
use mod_api::*;
use rekkit_hooks::game::{Game, known_key};
use rekkit_hooks::model_box::block_box;
use tc::aspect::find;
use tc::essentia::{JAR_CAP, Jar};

const PULL_EVERY: i64 = 5;
const LIQUID: &str = "thaumrust_4:item/phial_of_essentia_overlay";

fn state(game: &mut Game<'_>, pos: [i32; 3]) -> Jar {
    vessel(&mut *game.host, pos, UP, |v| match v {
        Vessel::Jar(j) => j.clone(),
        Vessel::Alembic(_) | Vessel::Reservoir(_) | Vessel::Advanced(_) | Vessel::Crystal(..) => {
            Jar::default()
        }
    })
    .unwrap_or_default()
}

fn set_filter(host: &mut dyn ServerHost, pos: [i32; 3], filter: Option<String>) {
    vessel(host, pos, UP, |v| {
        if let Vessel::Jar(j) = v {
            j.filter = filter;
        }
    });
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let held = game.held().map(|s| s.item.clone()).unwrap_or_default();
    let engine = game.held().and_then(|s| game.engine(s));
    let jar = state(&mut game, pos);
    let wand = match game.player {
        Some(p) => crate::wand::held(&mut *game.host, p).is_some(),
        None => false,
    };
    let sneak = game.is_sneaking();

    if held == LABEL {
        let Some(aspect) = jar.aspect.clone().filter(|_| jar.filter.is_none()) else {
            return;
        };
        set_filter(&mut *game.host, pos, Some(aspect));
        cancel(event);
        game.consume_held();
        game.sync(pos);
        return;
    }

    if sneak && held.is_empty() && jar.filter.is_some() {
        set_filter(&mut *game.host, pos, None);
        let Some(key) = game.key(LABEL) else {
            return;
        };
        let Some(label) = ItemStack::new(key, 1) else {
            return;
        };
        let label = game.stack(&label);
        cancel(event);
        game.give(&label);
        game.sync(pos);
        return;
    }

    if sneak && (held.is_empty() || wand) {
        if let Some(aspect) = jar.aspect.clone() {
            take(&mut *game.host, pos, UP, &aspect, jar.amount);
        }
        cancel(event);
        game.sync(pos);
        return;
    }

    if held == PHIAL_EMPTY {
        let Some(aspect) = jar.aspect.clone() else {
            return;
        };
        if jar.amount < PHIAL_AMOUNT {
            return;
        }
        let got = take(&mut *game.host, pos, UP, &aspect, PHIAL_AMOUNT);
        if got <= 0 {
            return;
        }
        let Some(key) = game.key(PHIAL_FULL) else {
            return;
        };
        let Some(mut phial) = ItemStack::new(key, 1) else {
            return;
        };
        stack::write(&mut phial, "aspects", &vec![(aspect, got)]);
        let full = game.stack(&phial);
        cancel(event);
        game.consume_held();
        game.give(&full);
        game.sync(pos);
        return;
    }

    if held == PHIAL_FULL {
        let Some(stored) = engine else {
            return;
        };
        let list: Vec<(String, i32)> = stack::read(&stored, "aspects").unwrap_or_default();
        if list.is_empty() {
            return;
        }
        let left: Vec<(String, i32)> = list
            .into_iter()
            .filter_map(|(a, n)| {
                let rest = add(&mut *game.host, pos, UP, &a, n);
                (rest > 0).then_some((a, rest))
            })
            .collect();
        let id = if left.is_empty() {
            PHIAL_EMPTY
        } else {
            PHIAL_FULL
        };
        let Some(key) = game.key(id) else {
            return;
        };
        let Some(mut phial) = ItemStack::new(key, 1) else {
            return;
        };
        if !left.is_empty() {
            stack::write(&mut phial, "aspects", &left);
        }
        let out = game.stack(&phial);
        cancel(event);
        game.consume_held();
        game.give(&out);
        game.sync(pos);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("jar")
        .blocks(&["warded_jar", "void_jar"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, JarPart) {
        log::error!("{JAR_WARDED}: {error:?}");
    }
}

struct JarPart;

#[mod_api::horizon_part]
impl BlockPart for JarPart {
    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        let jar = super::load_jar(&nbt);
        event.output = jar.amount * 14 / 64 + i32::from(jar.amount > 0);
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        let pos = event.pos;
        let mut game = Game::at(host, event.level).with_player(player, None);
        let Some(held) = game.main_hand().and_then(|s| game.engine(&s)) else {
            return;
        };
        let aspects: Vec<(String, i32)> = stack::read(&held, "aspects").unwrap_or_default();
        let filter: Option<String> = stack::read(&held, "filter");
        if aspects.is_empty() && filter.is_none() {
            return;
        }
        let void = game.native_block(pos) == JAR_VOID;
        let (aspect, amount) = aspects
            .into_iter()
            .next()
            .map_or((None, 0), |(a, n)| (Some(a), n));
        game.native_with_mod_block_entity(pos, |other| {
            save_jar(
                &mut other.nbt,
                &Jar {
                    aspect,
                    amount,
                    filter,
                    void,
                },
            );
        });
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for JarPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks |= matches!(event.block, JAR_WARDED | JAR_VOID);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let [x, y, z] = event.pos;
        if Game::new(host).is_none_or(|game| game.game_time() % PULL_EVERY != 0) {
            return;
        }
        let mut jar = load_jar(&event.entity.nbt);
        if jar.amount < JAR_CAP && tube::fill_jar(host, [x, y + 1, z], &mut jar) {
            save_jar(&mut event.entity.nbt, &jar);
        }
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let jar = load_jar(&event.entity.nbt);
        let id = if jar.void { JAR_VOID } else { JAR_WARDED };
        let Some(key) = known_key(id) else {
            return;
        };
        let Some(mut item) = ItemStack::new(key, 1) else {
            return;
        };
        if let Some(aspect) = jar.aspect.as_ref().filter(|_| jar.amount > 0) {
            stack::write(&mut item, "aspects", &[(aspect.clone(), jar.amount)]);
        }
        if let Some(filter) = &jar.filter {
            stack::write(&mut item, "filter", filter);
        }
        event.drops.push(item);
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        crate::hud::seen_block(event.pos, &event.entity.nbt);
        let jar = super::load_jar(&event.entity.nbt);
        if let Some(aspect) = jar.aspect.as_deref().filter(|_| jar.amount > 0) {
            let fill = jar.amount.min(JAR_CAP) as f32 / JAR_CAP as f32;
            let colour = find(aspect).map_or(0x00FF_FFFF, |a| a.colour);
            let top = (1.0 + 10.0 * fill) / 16.0;
            for (corners, uv) in block_box(
                [3.5 / 16.0, 1.0 / 16.0, 3.5 / 16.0],
                [12.5 / 16.0, top, 12.5 / 16.0],
            ) {
                event.draw.quad(LIQUID, corners, uv, colour);
            }
        }
        if let Some(filter) = jar.filter.as_deref() {
            let label = format!("thaumrust_4:aspect/{filter}");
            for (corners, uv) in block_box(
                [3.5 / 16.0, 4.0 / 16.0, 2.8 / 16.0],
                [12.5 / 16.0, 11.0 / 16.0, 3.2 / 16.0],
            ) {
                event.draw.quad(&label, corners, uv, 0x00FF_FFFF);
            }
        }
    }
}
