//! Railcraft's signals: the aspects a block of track shows, how two signals combine them, the lamps and boxes
//! that pass them on as light or redstone, the tuner and surveyor that pair them, and the track between two
//! signals.

/// A block position.
pub type Pos = [i32; 3];

/// Redstone strength a signal or detector gives when it is on. The Java gives a boolean; the level is the
/// engine's (UNSURE).
pub const POWER: u8 = 15;
/// Light a lit signal gives (`TileSignalBase#getLightValue`).
pub const LIGHT: u8 = 5;
/// Ticks a block signal's track check waits between tests.
pub const TRACK_CHECK: u32 = 2048;
/// Ticks between pairing checks.
pub const PAIR_CHECK: u32 = 128;

/// A cart as a block signal's box sees it: its position, and its motion as `[x, y, z]` (`y` is vertical).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxCart {
    pub pos: [f64; 3],
    pub motion: [f64; 3],
}

/// What a signal shows, in `SignalAspect` declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Green,
    BlinkYellow,
    Yellow,
    BlinkRed,
    Red,
    Off,
}

impl Aspect {
    /// The declaration ordinal, which `most_restrictive` compares.
    fn ordinal(self) -> u8 {
        match self {
            Aspect::Green => 0,
            Aspect::BlinkYellow => 1,
            Aspect::Yellow => 2,
            Aspect::BlinkRed => 3,
            Aspect::Red => 4,
            Aspect::Off => 5,
        }
    }

    /// `SignalAspect#isLit`: off is never lit; the blinks are lit only while `blink_on`.
    pub fn lit(self, blink_on: bool) -> bool {
        match self {
            Aspect::Off => false,
            Aspect::BlinkYellow | Aspect::BlinkRed => blink_on,
            _ => true,
        }
    }

    /// Light a signal gives: `LIGHT` when lit.
    pub fn light(self, blink_on: bool) -> u8 {
        if self.lit(blink_on) {
            LIGHT
        } else {
            0
        }
    }
}

/// `SignalAspect#mostRestrictive`: both missing gives red, one missing gives the other. Off against anything
/// (off too) gives red. Otherwise the later declaration wins, so red beats yellow and green, and a steady
/// aspect beats its blink.
pub fn most_restrictive(first: Option<Aspect>, second: Option<Aspect>) -> Aspect {
    match (first, second) {
        (None, None) => Aspect::Red,
        (None, Some(b)) => b,
        (Some(a), None) => a,
        (Some(a), Some(b)) if a == Aspect::Off || b == Aspect::Off => Aspect::Red,
        (Some(a), Some(b)) => {
            if a.ordinal() > b.ordinal() {
                a
            } else {
                b
            }
        }
    }
}

/// How a signal stands in its pairing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Waiting for a retest, or being paired.
    Blink,
    Unpaired,
    Paired,
}

/// `SignalBlock#determineAspect`: a block signal's aspect. Blink while waiting or being paired, red blink
/// when unpaired; otherwise the more restrictive of its own track aspect and the other signal's (green when
/// there is none).
pub fn pair_aspect(link: Link, mine: Aspect, other: Option<Aspect>) -> Aspect {
    match link {
        Link::Blink => Aspect::BlinkYellow,
        Link::Unpaired => Aspect::BlinkRed,
        Link::Paired => most_restrictive(Some(mine), Some(other.unwrap_or(Aspect::Green))),
    }
}

/// The box of a block of track: `[min, max + 1)` of the two track positions, as `CartTools#getMinecartsIn`
/// takes it (the entities whose box overlaps it).
pub fn box_bounds(mine: Pos, other: Pos) -> (Pos, Pos) {
    let min = [0, 1, 2].map(|i| mine[i].min(other[i]));
    let max = [0, 1, 2].map(|i| mine[i].max(other[i]) + 1);
    (min, max)
}

/// `SignalBlock#determineMyAspect`. `other` is the other track (None: red). A cart that is stopped (its
/// horizontal motion under 0.08) gives red. Past the midpoint line, a cart moving toward this signal gives
/// red. Any other cart gives yellow, and none gives green. The line is 3 blocks from this track toward
/// the other one.
pub fn box_aspect(mine: Pos, other: Option<Pos>, carts: &[BoxCart]) -> Aspect {
    let Some(other) = other else {
        return Aspect::Red;
    };
    let z_axis = (mine[0] - other[0]).abs() < (mine[2] - other[2]).abs();
    let x_line = mine[0] + if other[0] > mine[0] { -3 } else { 3 };
    let z_line = mine[2] + if other[2] > mine[2] { -3 } else { 3 };
    let mut aspect = Aspect::Green;
    for c in carts {
        let cx = c.pos[0].floor() as i32;
        let cz = c.pos[2].floor() as i32;
        let [mx, _, mz] = c.motion;
        if mx.abs() < 0.08 && mz.abs() < 0.08 {
            return Aspect::Red;
        }
        if z_axis {
            if (cz > z_line && mz < 0.0) || (cz < z_line && mz > 0.0) {
                return Aspect::Red;
            }
        } else if (cx > x_line && mx < 0.0) || (cx < x_line && mx > 0.0) {
            return Aspect::Red;
        }
        aspect = Aspect::Yellow;
    }
    aspect
}

/// A distant signal's aspect: unpaired blinks red, being paired blinks yellow, else the controller's.
pub fn distant_aspect(link: Link, controller: Option<Aspect>) -> Aspect {
    match link {
        Link::Unpaired => Aspect::BlinkRed,
        Link::Blink => Aspect::BlinkYellow,
        Link::Paired => controller.unwrap_or(Aspect::BlinkRed),
    }
}

/// A dual distant signal: top and bottom from its first and second controllers. A missing side blinks red.
pub fn dual_distant(first: Option<Aspect>, second: Option<Aspect>) -> (Aspect, Aspect) {
    (
        first.unwrap_or(Aspect::BlinkRed),
        second.unwrap_or(Aspect::BlinkRed),
    )
}

/// A controller box's aspect: its powered or default aspect, combined with the aspects of the box tiles
/// next to it.
pub fn controller_aspect(
    powered: bool,
    powered_aspect: Aspect,
    default: Aspect,
    next: &[Aspect],
) -> Aspect {
    let own = if powered { powered_aspect } else { default };
    next.iter()
        .fold(own, |a, &b| most_restrictive(Some(a), Some(b)))
}

/// `TileBoxReceiver#isEmitingRedstone` and the relay's: a box emits while its aspect is one of `power_on`.
pub fn emitting(aspect: Aspect, power_on: &[Aspect]) -> bool {
    power_on.contains(&aspect)
}

/// `TileBoxReceiver#isPoweringTo` and the relay's: the redstone a side gets. Nothing toward another box.
pub fn power_out(aspect: Aspect, power_on: &[Aspect], side_is_box: bool) -> u8 {
    if !side_is_box && emitting(aspect, power_on) {
        POWER
    } else {
        0
    }
}

/// `TileBoxCapacitor`: a neighbour that emits resets the count to `to_power` (200 by default), and the count
/// falls by one a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacitor {
    pub ticks: u32,
    pub to_power: u32,
}

impl Default for Capacitor {
    fn default() -> Self {
        Self {
            ticks: 0,
            to_power: 200,
        }
    }
}

impl Capacitor {
    /// `onNeighborStateChange`: a neighbour box that emits charges the capacitor.
    pub fn trigger(&mut self, neighbour_emitting: bool) {
        if neighbour_emitting {
            self.ticks = self.to_power;
        }
    }

    /// `g`: one tick down. True on the tick the count reaches 0, when the neighbours are told.
    pub fn tick(&mut self) -> bool {
        if self.ticks == 0 {
            return false;
        }
        self.ticks -= 1;
        self.ticks == 0
    }

    /// `getBoxSignalAspect`: red while the count is above 0, else off.
    pub fn aspect(&self) -> Aspect {
        if self.ticks > 0 {
            Aspect::Red
        } else {
            Aspect::Off
        }
    }

    /// `isPoweringTo`: redstone while counting, to every side but a box's.
    pub fn power_out(&self, side_is_box: bool) -> u8 {
        if !side_is_box && self.ticks > 0 {
            POWER
        } else {
            0
        }
    }
}

/// `TileSwitchMotor#g`: its switch aspect is whether the aspect is one of its `switch_on` aspects (set on its
/// screen through a crowbar). The switch is set only when that changes, to `aspect on or redstone`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwitchMotor {
    pub active: bool,
}

impl SwitchMotor {
    /// Returns the new state of the switch when it must be set.
    pub fn tick(&mut self, aspect: Aspect, switch_on: &[Aspect], powered: bool) -> Option<bool> {
        let active = switch_on.contains(&aspect);
        if self.active == active {
            return None;
        }
        self.active = active;
        Some(active || powered)
    }
}

/// The signal and box tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    BlockSignal,
    DualBlockSignal,
    Distant,
    DualDistant,
    SwitchLever,
    SwitchMotor,
    BoxController,
    BoxReceiver,
    BoxCapacitor,
    BoxBlockRelay,
}

/// `IControllerTile`: a tile that starts a pairing.
pub fn is_controller(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::BlockSignal | Tile::BoxController | Tile::BoxBlockRelay
    )
}

/// `IReceiverTile`: a tile that is paired to.
pub fn is_receiver(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Distant
            | Tile::DualDistant
            | Tile::DualBlockSignal
            | Tile::SwitchMotor
            | Tile::BoxReceiver
    )
}

/// `ISignalBlockTile`: a block signal or a block relay, which the surveyor pairs.
pub fn is_block(tile: Tile) -> bool {
    matches!(tile, Tile::BlockSignal | Tile::BoxBlockRelay)
}

/// The pairings a tile keeps (`AbstractPair#getMaxPairings`). A pairing past this drops the oldest; nothing is
/// refused.
pub fn max_pairings(tile: Tile) -> u8 {
    match tile {
        Tile::BlockSignal => 1,
        Tile::BoxBlockRelay => 2,
        Tile::DualDistant => 2,
        _ => 1,
    }
}

/// A tuner's or surveyor's stored first tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stored {
    pub tile: Tile,
    /// A tile of that kind is still at the stored position.
    pub exists: bool,
    /// The stored position's chunk is loaded.
    pub loaded: bool,
    /// The track of a block signal, for the surveyor.
    pub track: Option<Pos>,
}

/// What a tuner or surveyor use does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The tile is stored as the first of a pair.
    Start,
    /// The same tile again: the pairing stops and the item is cleared.
    Stop,
    /// The two are paired and the item is cleared.
    Paired,
    /// The first tile is gone and its chunk is loaded: the item is cleared.
    Gone,
    /// The first tile's chunk is not loaded.
    Unloaded,
    /// No track near the signal.
    NoTrack,
    /// Nothing happens.
    Refused,
}

/// `ItemSignalTuner#a`. A controller tapped starts a pairing, or stops it when it is the stored one. A receiver
/// tapped pairs with the stored controller; with the controller gone it clears the item, and with its chunk
/// unloaded it clears the item too. A receiver with nothing stored is refused. `same` is true when the tapped
/// tile is the stored one.
pub fn tune(stored: Option<Stored>, tapped: Tile, same: bool) -> Step {
    if is_controller(tapped) {
        return match stored {
            Some(_) if same => Step::Stop,
            _ => Step::Start,
        };
    }
    if !is_receiver(tapped) {
        return Step::Refused;
    }
    match stored {
        None => Step::Refused,
        Some(s) if s.exists && is_controller(s.tile) => Step::Paired,
        Some(s) if s.loaded => Step::Gone,
        Some(_) => Step::Unloaded,
    }
}

/// `ItemSignalBlockSurveyor#a`. The tapped tile must be a block tile. With no track near it, nothing happens.
/// The first use stores it. The same tile again stops. The second pairs the two when both have a track and
/// `connected_along_axis` joins them; a failed pair is refused and keeps the item. A first tile that is gone
/// clears the item; one in an unloaded chunk keeps it.
pub fn survey(
    rails: &dyn Rails,
    stored: Option<Stored>,
    tapped: Tile,
    same: bool,
    tapped_track: Option<Pos>,
) -> Step {
    if !is_block(tapped) {
        return Step::Refused;
    }
    let Some(track) = tapped_track else {
        return Step::NoTrack;
    };
    let Some(s) = stored else {
        return Step::Start;
    };
    if same {
        Step::Stop
    } else if s.exists {
        match s.track {
            Some(other) if connected_along_axis(rails, other, track) => Step::Paired,
            _ => Step::Refused,
        }
    } else if s.loaded {
        Step::Gone
    } else {
        Step::Unloaded
    }
}

/// The world behind the track checks.
pub trait Rails {
    /// Whether there is track at `pos`.
    fn rail_at(&self, pos: Pos) -> bool;
    /// Whether the chunk holding `pos` is loaded.
    fn loaded(&self, pos: Pos) -> bool;
    /// The carts whose box overlaps `pos`, as their box sees them.
    fn carts_at(&self, pos: Pos) -> Vec<BoxCart>;
}

/// The result of `SignalBlock#locateTrack`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Track(Pos),
    /// A tile on the way is in an unloaded chunk.
    Unknown,
    Missing,
}

/// `SignalBlock#locateTrack`: the signal's own column, then 1 and 2 blocks away in x and z (negative first),
/// each column from 2 above to 3 below. An unloaded tile ends the search as unknown.
pub fn locate_track(rails: &dyn Rails, signal: Pos) -> Found {
    let [x, y, z] = signal;
    for (dx, dz) in [
        (0, 0),
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (-2, 0),
        (2, 0),
        (0, -2),
        (0, 2),
    ] {
        for dy in [2, 1, 0, -1, -2, -3] {
            let p = [x + dx, y + dy, z + dz];
            if !rails.loaded(p) {
                return Found::Unknown;
            }
            if rails.rail_at(p) {
                return Found::Track(p);
            }
        }
    }
    Found::Missing
}

/// `TrackTools#areTracksConnectedAlongAxis`: two tracks on one x or z line (both must be at height 0 or
/// above). Walking from one to the other, each loaded tile without track is stepped over by one block down
/// onto track, or up onto track, and when neither exists the tracks are not connected.
pub fn connected_along_axis(rails: &dyn Rails, a: Pos, b: Pos) -> bool {
    if a[1] < 0 || b[1] < 0 {
        return false;
    }
    if a[0] != b[0] && a[2] != b[2] {
        return false;
    }
    if a[0] != b[0] {
        let y = if a[0] < b[0] { a[1] } else { b[1] };
        line_connected(rails, a[0], b[0], y, |t, y| [t, y, a[2]])
    } else if a[2] != b[2] {
        let y = if a[2] < b[2] { a[1] } else { b[1] };
        line_connected(rails, a[2], b[2], y, |t, y| [a[0], y, t])
    } else {
        true
    }
}

fn line_connected(
    rails: &dyn Rails,
    from: i32,
    to: i32,
    mut y: i32,
    at: impl Fn(i32, i32) -> Pos,
) -> bool {
    for t in from.min(to)..=from.max(to) {
        let p = at(t, y);
        if rails.loaded(p) && !rails.rail_at(p) {
            if rails.rail_at(at(t, y - 1)) {
                y -= 1;
            } else {
                if !rails.rail_at(at(t, y + 1)) {
                    return false;
                }
                y += 1;
            }
        }
    }
    true
}
