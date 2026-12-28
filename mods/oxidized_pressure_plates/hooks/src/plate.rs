//! The eight plates (`BlockMultiPressurePlate`): who presses them, their signal, click and support.
//!
//! The hooks of a block cannot look for entities and write, so they note the plate, and the end of
//! the same server tick looks at it.

use mod_api::*;
use rekkit_hooks::Game;
use std::collections::BTreeSet;
use std::sync::Mutex;

const NAMESPACE: &str = "oxidized_pressure_plates:";
const PRESSED: &str = "powered";
/// Ticks between two looks at a pressed plate (`tickRate`).
const LOOK_EVERY: i32 = 20;
const FULL: i32 = 15;
/// The part of the block in which someone counts (`getSensitiveAABB`).
const LOW: [f64; 3] = [0.125, 0.0, 0.125];
const HIGH: [f64; 3] = [0.875, 0.25, 0.875];
/// The original's `random.click` at volume 0.3, pitch 0.6 going down and 0.5 coming up. These
/// events already hold those numbers, so they play at 1.0.
const CLICK_ON: &str = "minecraft:block.stone_pressure_plate.click_on";
const CLICK_OFF: &str = "minecraft:block.stone_pressure_plate.click_off";
const VOLUME: f32 = 1.0;
const PITCH: f32 = 1.0;
const FENCES: &str = "minecraft:fences";
/// The creative tab that lists the plates.
const TAB: &str = "minecraft:redstone_blocks";

type Pos = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Obsidian,
    Mossy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plate {
    name: &'static str,
    kind: Kind,
    silent: bool,
}

const fn plate(name: &'static str, kind: Kind, silent: bool) -> Plate {
    Plate { name, kind, silent }
}

/// In the order of the creative tab.
const PLATES: [Plate; 8] = [
    plate("obsidian_pressure_plate", Kind::Obsidian, false),
    plate("shrouded_obsidian_pressure_plate", Kind::Obsidian, false),
    plate("silent_obsidian_pressure_plate", Kind::Obsidian, true),
    plate(
        "shrouded_silent_obsidian_pressure_plate",
        Kind::Obsidian,
        true,
    ),
    plate("mossy_pressure_plate", Kind::Mossy, false),
    plate("shrouded_mossy_pressure_plate", Kind::Mossy, false),
    plate("silent_mossy_pressure_plate", Kind::Mossy, true),
    plate("shrouded_silent_mossy_pressure_plate", Kind::Mossy, true),
];

/// The plate with this block id; none for any other block.
fn plate_of(id: &str) -> Option<&'static Plate> {
    let name = id.strip_prefix(NAMESPACE)?;
    PLATES.iter().find(|plate| plate.name == name)
}

/// What an entity on a plate is to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Body {
    Player,
    Mob,
    Other,
}

/// `kind` is the entity's type, `mob` whether the engine holds it as a mob.
fn body(kind: &str, mob: bool) -> Body {
    match kind {
        "minecraft:player" => Body::Player,
        // The one mob that ignores plates.
        "minecraft:bat" => Body::Other,
        _ if mob => Body::Mob,
        _ => Body::Other,
    }
}

fn counts(kind: Kind, body: Body) -> bool {
    match kind {
        Kind::Obsidian => body == Body::Player,
        Kind::Mossy => body == Body::Mob,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Rest,
    Press,
    Hold,
    Release,
}

fn next(pressed: bool, found: bool) -> Next {
    match (pressed, found) {
        (false, false) => Next::Rest,
        (false, true) => Next::Press,
        (true, true) => Next::Hold,
        (true, false) => Next::Release,
    }
}

/// The sound, volume and pitch of the click a change makes, if it makes one.
fn click(silent: bool, next: Next) -> Option<(&'static str, f32, f32)> {
    match next {
        _ if silent => None,
        Next::Press => Some((CLICK_ON, VOLUME, PITCH)),
        Next::Release => Some((CLICK_OFF, VOLUME, PITCH)),
        Next::Rest | Next::Hold => None,
    }
}

/// The signal at a face of the plate: weak at each, strong (`direct`) only into the block below.
fn signal(pressed: bool, direct: bool, down: bool) -> i32 {
    if pressed && (!direct || down) {
        FULL
    } else {
        0
    }
}

fn sensitive_box(pos: Pos) -> [[f64; 3]; 2] {
    let at = |corner: [f64; 3]| std::array::from_fn(|axis| f64::from(pos[axis]) + corner[axis]);
    [at(LOW), at(HIGH)]
}

fn below([x, y, z]: Pos) -> Pos {
    [x, y - 1, z]
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Job {
    Look,
    /// A pressed plate was removed: what the block below powered has to hear of it.
    Removed,
}

/// What the end of this server tick has to do, by dimension and place.
static JOBS: Mutex<BTreeSet<(String, Pos, Job)>> = Mutex::new(BTreeSet::new());

fn note(dimension: &str, pos: BlockPos, job: Job) {
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.insert((dimension.to_string(), [pos.x, pos.y, pos.z], job));
    }
}

/// `Hooks::server_stopped`: nothing carries over into the next world.
pub fn stopped() {
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.clear();
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let jobs = JOBS.lock().map(|mut jobs| std::mem::take(&mut *jobs));
    for (dimension, pos, job) in jobs.unwrap_or_default() {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let mut game = Game::at(host, level);
        match job {
            Job::Look => look(&mut game, pos),
            Job::Removed => game.native_update_signal_neighbors(below(pos)),
        }
    }
}

/// Whether someone the plate answers to is on it. The engine leaves spectators out.
fn found(game: &Game, pos: Pos, kind: Kind) -> bool {
    let [low, high] = sensitive_box(pos);
    let near = game.level.entities_in(&*game.host, low, high);
    near.unwrap_or_default().into_iter().any(|entity| {
        let Some(id) = entity.kind(&*game.host) else {
            return false;
        };
        let mob = game.host.mob(entity).is_some();
        counts(kind, body(&id.id(&*game.host), mob))
    })
}

/// `setStateIfMobInteractsWithPlate`.
fn look(game: &mut Game, pos: Pos) {
    let Some(plate) = plate_of(&game.native_block(pos)) else {
        return;
    };
    let pressed = game.native_block_property(pos, PRESSED).as_deref() == Some("true");
    let next = next(pressed, found(game, pos, plate.kind));
    if matches!(next, Next::Press | Next::Release) {
        let now = if next == Next::Press { "true" } else { "false" };
        game.native_set_block_property(pos, PRESSED, now);
        game.native_update_signal_neighbors(pos);
        game.native_update_signal_neighbors(below(pos));
    }
    if let Some((sound, volume, pitch)) = click(plate.silent, next) {
        let [x, y, z] = pos.map(f64::from);
        game.play_sound(sound, [x + 0.5, y + 0.1, z + 0.5], volume, pitch);
    }
}

/// Looks again later, while the plate is pressed. Only a block's own hooks can ask for its tick.
fn look_later(level: &mut dyn LevelWriteHost, state: BlockState, pos: BlockPos) {
    if level.state_property(state, PRESSED) == Some("true") {
        level.schedule_block_tick([pos.x, pos.y, pos.z], state.block(), LOOK_EVERY);
    }
}

/// Attached to our eight blocks only, so no other block reaches it.
struct Part;

pub fn register(r: &mut dyn Registrar) {
    for plate in PLATES {
        let key = r.block_key(&format!("{NAMESPACE}{}", plate.name));
        r.block_part(key, Part);
    }
}

/// Puts the plates at the end of vanilla's Redstone tab.
pub fn edit_creative_mode_tab_contents(
    host: &dyn Host,
    event: &mut EditCreativeModeTabContentsEvent<'_>,
) {
    let stacks = creative_items(&event.tab.to_string())
        .into_iter()
        .filter_map(|id| host.item_key(&Identifier::parse(&id).ok()?))
        .map(ItemStack::of);
    event
        .edits
        .extend(stacks.map(|stack| CreativeTabEdit::Append { stack }));
}

/// The items to append to the creative tab `tab`, in order.
fn creative_items(tab: &str) -> Vec<String> {
    let plates = PLATES.iter().filter(|_| tab == TAB);
    plates
        .map(|plate| format!("{NAMESPACE}{}", plate.name))
        .collect()
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if !level.is_client_side() && level.state_property(event.state, PRESSED) != Some("true") {
            note(event.dimension, event.pos, Job::Look);
        }
    }

    /// Also heard when the plate goes down or up, which starts the looking.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        look_later(level, event.state, event.pos);
        Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        look_later(level, event.state, event.pos);
        note(event.dimension.key().id(), event.pos, Job::Look);
        Flow::Cancel
    }

    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        note(event.dimension.key().id(), event.pos, Job::Look);
        Flow::Cancel
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pressed = level.state_property(event.state, PRESSED) == Some("true");
        event.signal = signal(pressed, event.direct, event.face == Direction::Down);
    }

    fn affect_neighbors_after_removal(
        &self,
        level: &dyn LevelHost,
        event: &mut AffectNeighborsAfterRemovalEvent<'_>,
    ) {
        if level.state_property(event.state, PRESSED) == Some("true") {
            event.updates.push(NeighbourUpdate::Neighbours);
            note(event.dimension.key().id(), event.pos, Job::Removed);
        }
    }

    /// A solid top or a fence below; the template drops the plate when this says no.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let under = below([event.pos.x, event.pos.y, event.pos.z]);
        let state = level.block_state(under)?;
        let fence = level.block_in_tag(state.block(), FENCES) == Some(true);
        Some(fence || level.face_sturdy(under, BlockFace::Up, SupportType::Rigid)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_plates_are_plates() {
        for plate in &PLATES {
            let id = format!("{NAMESPACE}{}", plate.name);
            assert_eq!(plate_of(&id), Some(plate));
            assert_eq!(plate.silent, plate.name.contains("silent"));
            assert_eq!(plate.kind == Kind::Mossy, plate.name.contains("mossy"));
        }
        assert_eq!(plate_of("minecraft:stone_pressure_plate"), None);
        assert_eq!(plate_of("other:mossy_pressure_plate"), None);
    }

    #[test]
    fn the_redstone_tab_lists_the_plates_in_the_original_order() {
        let order = [
            "oxidized_pressure_plates:obsidian_pressure_plate",
            "oxidized_pressure_plates:shrouded_obsidian_pressure_plate",
            "oxidized_pressure_plates:silent_obsidian_pressure_plate",
            "oxidized_pressure_plates:shrouded_silent_obsidian_pressure_plate",
            "oxidized_pressure_plates:mossy_pressure_plate",
            "oxidized_pressure_plates:shrouded_mossy_pressure_plate",
            "oxidized_pressure_plates:silent_mossy_pressure_plate",
            "oxidized_pressure_plates:shrouded_silent_mossy_pressure_plate",
        ];
        assert_eq!(creative_items("minecraft:redstone_blocks"), order);
        assert!(creative_items("minecraft:building_blocks").is_empty());
        assert!(creative_items("minecraft:search").is_empty());
    }

    #[test]
    fn players_press_obsidian_and_mobs_press_mossy() {
        let player = body("minecraft:player", false);
        let pig = body("minecraft:pig", true);
        assert!(counts(Kind::Obsidian, player) && !counts(Kind::Mossy, player));
        assert!(counts(Kind::Mossy, pig) && !counts(Kind::Obsidian, pig));
        for other in [body("minecraft:item", false), body("minecraft:bat", true)] {
            assert!(!counts(Kind::Obsidian, other) && !counts(Kind::Mossy, other));
        }
    }

    #[test]
    fn a_plate_goes_down_stays_and_comes_up() {
        assert_eq!(next(false, false), Next::Rest);
        assert_eq!(next(false, true), Next::Press);
        assert_eq!(next(true, true), Next::Hold);
        assert_eq!(next(true, false), Next::Release);
    }

    #[test]
    fn only_changes_click_and_silent_plates_never_do() {
        let on = "minecraft:block.stone_pressure_plate.click_on";
        let off = "minecraft:block.stone_pressure_plate.click_off";
        assert_eq!(click(false, Next::Press), Some((on, 1.0, 1.0)));
        assert_eq!(click(false, Next::Release), Some((off, 1.0, 1.0)));
        assert_eq!(click(false, Next::Hold), None);
        assert_eq!(click(false, Next::Rest), None);
        for next in [Next::Rest, Next::Press, Next::Hold, Next::Release] {
            assert_eq!(click(true, next), None);
        }
    }

    #[test]
    fn strong_only_into_the_block_below() {
        assert_eq!(signal(true, false, false), 15);
        assert_eq!(signal(true, false, true), 15);
        assert_eq!(signal(true, true, true), 15);
        assert_eq!(signal(true, true, false), 0);
        for (direct, down) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_eq!(signal(false, direct, down), 0);
        }
    }

    #[test]
    fn the_box_leaves_out_the_outer_pixels() {
        let [low, high] = sensitive_box([-1, 64, 2]);
        assert_eq!(low, [-0.875, 64.0, 2.125]);
        assert_eq!(high, [-0.125, 64.25, 2.875]);
    }
}
