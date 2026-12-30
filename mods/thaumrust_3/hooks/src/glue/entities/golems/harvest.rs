use super::body;
use super::errand::{Notes, stands_still};
use super::goals_common::{Trip, Walking};
use super::render::{self, Motion};
use mod_api::*;
use tc::golems::state::{Core, GolemKind};

const LOOK_FOR_CROPS: u32 = 3;

const REST: u32 = 10;

const NEAR_SQ: f64 = 1.0;
const PICKUP_DELAY: u32 = 10;

const CROPS: &str = "minecraft:crops";

const FARMLAND: &str = "minecraft:farmland";
const STOP_LIGHT: [&str; 2] = ["minecraft:slabs", "minecraft:stairs"];
const BLOCK_DROPS: &str = "minecraft:block_drops";
const COCOA: &str = "minecraft:cocoa";

const PLANT_AT: [[i32; 2]; 9] = [
    [0, 0],
    [0, 1],
    [1, 0],
    [1, 1],
    [-1, 0],
    [0, -1],
    [-1, -1],
    [-1, 1],
    [1, -1],
];

pub fn register(r: &mut dyn Registrar) {
    r.entity_part(&body::entity_id(GolemKind::Straw), Harvester);
}

pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    NOTES.left(event);
}

#[derive(Clone, Copy, Default)]
struct Note {
    age: u32,

    rest: u32,
    crop: Option<[i32; 3]>,
}

static NOTES: Notes<Note> = Notes::new();

fn is_column(block: &str) -> bool {
    matches!(block, "minecraft:sugar_cane" | "minecraft:cactus")
}

fn is_grown(block: &str, crop: bool, age: Option<u32>, under_same: bool) -> bool {
    match block {
        "minecraft:melon" | "minecraft:pumpkin" => true,

        "minecraft:melon_stem" | "minecraft:pumpkin_stem" => false,
        COCOA => age == Some(2),
        "minecraft:nether_wart" | "minecraft:beetroots" => age >= Some(3),
        _ if is_column(block) => under_same,
        _ => crop && age == Some(7),
    }
}

fn is_seed<B: PartialEq>(crop: &B, ages: bool, placed: Option<B>) -> bool {
    ages && placed.as_ref() == Some(crop)
}

fn places(block: &str) -> usize {
    if block == COCOA || is_column(block) {
        1
    } else {
        PLANT_AT.len()
    }
}

fn grown_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockState> {
    let state = level.block_state(host, pos)?;
    let block = state.block();
    let above = level.block(host, [pos[0], pos[1] + 1, pos[2]]);
    let states = host.block_states();
    let age = state.property(&states, "age").ok().flatten();
    let age = age.and_then(|age| age.parse().ok());
    let crop = host.block_in_tag(block, CROPS) == Some(true);
    is_grown(&block.id(host), crop, age, above == Some(block)).then_some(state)
}

struct Harvester;

#[mod_api::horizon_part]
impl EntityPart for Harvester {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(3, GoToCrop::default());
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let (rested, due) = NOTES.noted(entity, |note| {
        note.age = note.age.wrapping_add(1);
        note.rest = note.rest.saturating_sub(1);
        (note.rest == 0, note.age.is_multiple_of(LOOK_FOR_CROPS))
    });
    if rested && stands_still(host, entity) && harvest_nearby(host, entity).is_some() {
        render::start(host, entity, Motion::Act);
        NOTES.noted(entity, |note| {
            note.rest = REST;
            note.crop = None;
        });
    } else if due {
        let crop = find(host, entity);
        NOTES.noted(entity, |note| note.crop = crop);
    }
}

fn spot(at: [f64; 3], range: i32, drawn: [i32; 3]) -> [i32; 3] {
    let from = [range, range / 4, range];
    std::array::from_fn(|i| (at[i] + f64::from(drawn[i] - from[i])).floor() as i32)
}

fn light_height(top: i32, bottom: i32, mut stops: impl FnMut(i32) -> bool) -> i32 {
    let highest = (bottom..=top).rev().find(|&y| stops(y));
    highest.map_or(bottom, |y| y + 1)
}

fn stops_light(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let block = state.block();
    host.block_states().light_dampening(state) > Some(0)
        || block.id(host) == FARMLAND
        || STOP_LIGHT
            .iter()
            .any(|tag| host.block_in_tag(block, tag) == Some(true))
}

fn find(host: &mut dyn ServerHost, entity: EntityRef) -> Option<[i32; 3]> {
    let range = body::state(host, entity)?.item_search_range().cast_signed();
    let level = entity.level(host)?;
    let at = entity.position(host)?;
    let spots = level.with_random(host, |random| {
        let mut draw = |bound: i32| random.next_int_bound(bound).unwrap_or(0);
        (0..range)
            .map(|_| {
                spot(
                    at,
                    range,
                    [draw(range * 2), draw(range / 2), draw(range * 2)],
                )
            })
            .collect::<Vec<_>>()
    })?;
    let columns: Vec<_> = spots.iter().map(|&[x, _, z]| (x, z)).collect();
    let dimension = host.dimension();
    let tops = host.surface_heights(dimension, &columns, Heightmap::WorldSurface);
    let tops = tops.ok()?;
    let (bottom, _) = level.height(host)?;
    spots.into_iter().zip(tops).find_map(|([x, y, z], top)| {
        let height = light_height(top?, bottom, |y| stops_light(host, level, [x, y, z]));
        let pos = [x, y.min(height), z];
        grown_at(host, level, pos).map(|_| pos)
    })
}

fn within_reach([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    let around = -1..=1;
    around.clone().flat_map(move |dx| {
        let beside = around.clone();
        around
            .clone()
            .flat_map(move |dy| beside.clone().map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

fn harvest_nearby(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(host)?;
    let at = entity.position(host)?.map(|v| v.floor() as i32);
    let (pos, crop) = within_reach(at).find_map(|pos| Some((pos, grown_at(host, level, pos)?)))?;
    let replants = body::state(host, entity)?.core == Core::Intelligence;
    harvest(host, level, pos, crop, replants)
}

fn harvest(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    crop: BlockState,
    replants: bool,
) -> Option<()> {
    let block = crop.block().id(host);
    let drops = match level.block_drops(host, pos, None, None) {
        Ok(drops) => drops.unwrap_or_default(),
        Err(error) => {
            log::error!("a straw golem got no drops at {pos:?}: {error:?}");
            return None;
        }
    };
    if is_column(&block) {
        fell_above(host, level, pos, crop.block());
    }
    if !level.remove_block(host, pos, false) {
        return None;
    }
    let ages = matches!(crop.property(&host.block_states(), "age"), Ok(Some(_)));
    let falls = host.game_rule(BLOCK_DROPS) != Ok(GameRuleValue::Bool(false));
    let mut places = PLANT_AT.iter().take(places(&block));
    for stack in drops {
        let seed = replants && is_seed(&crop.block(), ages, host.item_block(stack.item()));
        let mut left = Some(stack);
        while let Some(stack) = left.take_if(|_| seed) {
            let planted = places.by_ref().any(|&[x, z]| {
                let place = [pos[0] + x, pos[1], pos[2] + z];
                plant(host, level, place, crop).is_some()
            });
            if !planted {
                left = Some(stack);
                break;
            }
            left = stack.shrink(1);
        }
        if let Some(stack) = left.filter(|_| falls) {
            drop_stack(host, level, pos, stack);
        }
    }
    Some(())
}

fn fell_above(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], block: BlockKey) {
    let above = (pos[1] + 1..).map(|y| [pos[0], y, pos[2]]);
    let above: Vec<_> = above
        .take_while(|&pos| level.block(host, pos) == Some(block))
        .collect();
    for pos in above.into_iter().rev() {
        if let Err(error) = level.destroy_block(host, pos, true, None, false) {
            log::warn!("a straw golem could not fell {pos:?}: {error:?}");
        }
    }
}

fn plant(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    crop: BlockState,
) -> Option<()> {
    let now = level.block_state(host, pos)?;
    if host.block_states().is_air(now) != Some(true) {
        return None;
    }
    let young = crop.with(&host.block_states(), "age", "0").ok()?;

    let fitted = level
        .update_from_neighbour_shapes_typed(host, pos, young)
        .ok()?;
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if fitted.block() != crop.block() || level.set_block(host, pos, fitted, flags) != Ok(true) {
        return None;
    }
    if let Err(error) = level.block_break_effect(host, pos, fitted) {
        log::warn!("no planting effect at {pos:?}: {error:?}");
    }
    Some(())
}

fn drop_stack(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: ItemStack) {
    let drawn = level.with_random(host, |random| {
        [0; 3].map(|_| f64::from(random.next_float() * 0.7) + 0.15)
    });
    let within = drawn.unwrap_or([0.5; 3]);
    let [x, y, z] = std::array::from_fn(|i| f64::from(pos[i]) + within[i]);
    if let Err(error) = level.spawn_item(host, x, y, z, stack, PICKUP_DELAY) {
        log::error!("a straw golem's harvest was lost at {pos:?}: {error:?}");
    }
}

#[derive(Default)]
struct GoToCrop {
    crop: [i32; 3],
    trip: Trip,
}

fn reaches(at: [f64; 3], crop: [i32; 3]) -> bool {
    at.iter()
        .zip(crop)
        .all(|(at, crop)| (at.floor() as i32 - crop).abs() <= 1)
}

impl Goal for GoToCrop {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        NOTES.noted(cx.mob().entity(), |note| note.crop.is_some())
    }

    fn can_continue(&mut self, _: &mut GoalContext<'_>) -> bool {
        self.trip.goes_on()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        *self = Self::default();
        if let Some(crop) = NOTES.noted(cx.mob().entity(), |note| note.crop) {
            let to = [
                f64::from(crop[0]) + 0.5,
                f64::from(crop[1]),
                f64::from(crop[2]) + 0.5,
            ];
            self.crop = crop;
            self.trip = Trip::begin(cx, to, NEAR_SQ);
        }
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if self.trip.step(cx) == Some(Walking::Going) {
            let mob = cx.mob();
            let at = mob.entity().position(cx.host());
            if mob.is_done(cx.host()) == Some(true) && at.is_some_and(|at| reaches(at, self.crop)) {
                self.trip.arrive();
            }
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        *self = Self::default();
        cx.stop_navigation();
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "golem_go_to_crop"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_are_grown_at_seven_wart_at_three_and_cocoa_at_two() {
        for crop in ["minecraft:wheat", "minecraft:carrots", "other:flax"] {
            assert!(is_grown(crop, true, Some(7), false));
            assert!(!is_grown(crop, true, Some(6), false));
        }
        assert!(!is_grown("minecraft:kelp", false, Some(7), false));
        assert!(is_grown("minecraft:nether_wart", false, Some(3), false));
        assert!(!is_grown("minecraft:nether_wart", false, Some(2), false));
        assert!(is_grown(COCOA, false, Some(2), false));
        assert!(!is_grown(COCOA, false, Some(1), false));
        assert!(!is_grown("minecraft:beetroots", true, None, false));
    }

    #[test]
    fn fruit_is_always_grown_and_its_stem_never() {
        assert!(is_grown("minecraft:melon", false, None, false));
        assert!(is_grown("minecraft:pumpkin", false, None, false));
        assert!(!is_grown("minecraft:melon_stem", true, Some(7), false));
        assert!(!is_grown("minecraft:pumpkin_stem", true, Some(7), false));
    }

    #[test]
    fn cane_and_cactus_are_grown_with_another_on_top() {
        for block in ["minecraft:sugar_cane", "minecraft:cactus"] {
            assert!(is_grown(block, false, Some(0), true));
            assert!(!is_grown(block, false, Some(7), false));
        }
    }

    #[test]
    fn it_looks_up_to_its_range_to_the_sides_and_a_quarter_up_and_down() {
        let at = [0.5, 64.0, -0.5];
        assert_eq!(spot(at, 10, [0, 0, 0]), [-10, 62, -11]);
        assert_eq!(spot(at, 10, [19, 4, 19]), [9, 66, 8]);
        assert_eq!(spot(at, 16, [31, 7, 31]), [15, 67, 14]);
    }

    #[test]
    fn a_crop_under_glass_comes_up_at_three_of_the_five_heights() {
        let height = light_height(71, -64, |y| y <= 63);
        assert_eq!(height, 64);
        let looks = (0..5).map(|drawn| spot([0.5, 64.0, 0.5], 10, [0, drawn, 0])[1].min(height));
        assert_eq!(looks.filter(|&y| y == 64).count(), 3);

        assert_eq!(light_height(71, -64, |y| y == 70 || y <= 63), 71);
        assert_eq!(light_height(71, -64, |_| false), -64);
    }

    #[test]
    fn it_reaches_the_blocks_around_the_one_it_stands_in() {
        let all: Vec<_> = within_reach([0, 64, 0]).collect();
        assert_eq!(all.len(), 27);
        assert_eq!(all[..2], [[-1, 63, -1], [-1, 63, 0]]);
        assert!(all.iter().all(|&pos| reaches([0.5, 64.0, 0.5], pos)));
        assert!(!reaches([0.5, 64.0, 0.5], [2, 64, 0]));
    }

    #[test]
    fn seeds_go_around_the_crop_but_beans_cane_and_cactus_only_back() {
        assert_eq!(places("minecraft:wheat"), 9);
        for block in [COCOA, "minecraft:sugar_cane", "minecraft:cactus"] {
            assert_eq!(places(block), 1);
        }
        assert_eq!(PLANT_AT[0], [0, 0]);
    }

    #[test]
    fn any_crop_that_ages_is_planted_with_the_drop_that_places_it() {
        assert!(is_seed(&"other:flax", true, Some("other:flax")));
        assert!(!is_seed(&"other:flax", true, None), "its fibre");
        assert!(!is_seed(&"other:flax", true, Some("minecraft:wheat")));

        let pumpkin = "minecraft:pumpkin";
        assert!(!is_seed(&pumpkin, false, Some(pumpkin)));
    }
}
