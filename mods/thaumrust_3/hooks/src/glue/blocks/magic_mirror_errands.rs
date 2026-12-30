//! What a mirror wants of a partner in another dimension, or that another part of a split level holds: errands,
//! which wait until a part with the partner ticks, also over a stop of the server (`magic_mirror_errands_file`). A mirror of another dimension can be read, but not changed. An item is in the world or in one errand, never in both.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use mod_api::*;
use serde::{Deserialize, Serialize};
use tc::magic_mirror::{Found, Mirror, Mirrors, Place, valid_link};

use super::hand_mirror_calls as calls;
use super::magic_mirror::Worlds;
use super::magic_mirror_errands_file::File;
use super::magic_mirror_transport::{effects, emerge};
use super::removed::{Removed, Saved};
use crate::glue::aura;

/// How long the parts with loaded chunks have, before the server's own part loads the partner's.
const LOAD_AFTER: Duration = Duration::from_millis(500);
/// How long a stack waits for a dimension that does not tick, before it goes back.
pub(super) const BACK_AFTER: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// A stack comes out, if the mirrors are a pair.
    Arrive,
    /// A stack that found no partner; the mirror forgets its link.
    Back,
    /// The partner broke.
    Unlink,
    /// The mirror just placed at `from` names this one.
    Link,
    /// The answer to `Link`: it is linked.
    Linked,
    /// A stack out of the hand mirror of this player comes out, if there is a mirror.
    HandArrive(u128),
    /// A stack that found no mirror, to where its player was.
    HandBack(u128),
    /// This player's hand mirror wants to know whether there is a mirror.
    Ask(u128),
}

/// To a mirror, from another.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Errand {
    /// Tells two equal stacks apart.
    id: u64,
    kind: Kind,
    from: Place,
    #[serde(skip)]
    stack: Option<Compound>,
    #[serde(skip, default = "Instant::now")]
    since: Instant,
}

impl PartialEq for Errand {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Errand {
    pub(super) fn stack(&self) -> Option<&Compound> {
        self.stack.as_ref()
    }

    pub(super) fn with_stack(self, stack: Option<Compound>) -> Self {
        Self { stack, ..self }
    }

    /// Nobody waits for the answer to a question once the server stopped.
    pub(super) fn outlives_the_server(&self) -> bool {
        !matches!(self.kind, Kind::Ask(_))
    }
}

/// Where the errands to a level were saved before they had a file: only read, and emptied.
static SAVED: Saved<Errand> = AttachmentType {
    namespace: "thaumrust_3",
    name: "mirror_errands",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |errands| {
            let mut all = Compound::default();
            for (n, errand) in errands.iter().enumerate() {
                let bytes = serde_json::to_vec(errand).map_err(|_| AttachmentError::Decode)?;
                let mut one = Compound::default();
                one.insert("errand".into(), Tag::ByteArray(bytes));
                if let Some(stack) = &errand.1.stack {
                    one.insert("stack".into(), Tag::Compound(stack.clone()));
                }
                all.insert(n.to_string().as_str().into(), Tag::Compound(one));
            }
            Ok(all)
        },
        decode: |saved| {
            let mut errands = Vec::new();
            while let Some(Tag::Compound(one)) =
                saved.get(&errands.len().to_string().as_str().into())
            {
                let Some(Tag::ByteArray(bytes)) = one.get(&"errand".into()) else {
                    return Err(AttachmentError::Decode);
                };
                let mut errand: ([i32; 3], Errand) =
                    serde_json::from_slice(bytes).map_err(|_| AttachmentError::Decode)?;
                if let Some(Tag::Compound(stack)) = one.get(&"stack".into()) {
                    errand.1.stack = Some(stack.clone());
                }
                errands.push(errand);
            }
            Ok(errands)
        },
    }),
    copy_on_death: false,
    sync: false,
};

static ERRANDS: Removed<Errand> = Removed::new();
static FILE: File = File::new();

/// `server_stopped`.
pub fn stopped() {
    ERRANDS.clear();
    FILE.forget();
}

pub(super) fn errand(kind: Kind, from: Place, stack: Option<Compound>) -> Errand {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    // Also other than those saved by an earlier run.
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let now = now.map_or(0, |now| now.as_micros() as u64);
    Errand {
        id: (now << 12) | (COUNT.fetch_add(1, Ordering::Relaxed) & 0xfff),
        kind,
        from,
        stack,
        since: Instant::now(),
    }
}

pub fn post(to: &Place, kind: Kind, from: Place, stack: Option<Compound>) {
    ERRANDS.push(&to.dimension, to.pos, errand(kind, from, stack));
}

/// Whether another part of the server may have the place. The server's own part knows which dimensions are open;
/// a region sees only its own.
fn may_be_elsewhere(host: &mut dyn ServerHost, at: &Place) -> bool {
    host.level(&at.dimension).is_some() || !aura::keeps_level(host)
}

/// Whether this part cannot change the place, but another may: that is so for all of an open other dimension.
pub fn is_away(host: &mut dyn ServerHost, at: &Place) -> bool {
    let other_level = at.dimension != host.dimension();
    (other_level || Worlds(host).get(at) == Found::Unreachable) && may_be_elsewhere(host, at)
}

/// Whether the mirror `at` is still to hear that the one at `from` took its link.
fn is_linking(from: &Place, at: &Place) -> bool {
    let answer = |errand: &Errand| errand.kind == Kind::Linked && errand.from == *from;
    ERRANDS.places(&at.dimension, answer).contains(&at.pos)
}

/// [`Worlds`], but a partner that another part holds is taken to point back: that part will see. One in another
/// dimension is read.
pub struct Trusting<'a> {
    pub worlds: Worlds<'a>,
    /// Whether one that was asked for is only to be reached by an errand.
    pub trusted: bool,
    last: Option<Place>,
}

impl<'a> Trusting<'a> {
    pub fn new(host: &'a mut dyn ServerHost) -> Self {
        Self {
            worlds: Worlds(host),
            trusted: false,
            last: None,
        }
    }
}

/// What to take for the truth about a mirror, asked for after the one at `last`; and whether it takes an errand to
/// reach it. One in another level that does not know of its link yet (`linking`) counts as linked.
fn trust(
    found: Found,
    last: Option<&Place>,
    other_level: bool,
    linking: impl FnOnce(&Place) -> bool,
    elsewhere: impl FnOnce() -> bool,
) -> (Found, bool) {
    match (found, last) {
        (Found::Unreachable, Some(last)) if elsewhere() => (pointing_to(last), true),
        (Found::Mirror(_), Some(last)) if other_level && linking(last) => (pointing_to(last), true),
        (found @ Found::Mirror(_), _) => (found, other_level),
        (found, _) => (found, false),
    }
}

fn pointing_to(link: &Place) -> Found {
    Found::Mirror(Mirror {
        link: Some(link.clone()),
        item_count: 0,
    })
}

impl Mirrors for Trusting<'_> {
    fn get(&mut self, at: &Place) -> Found {
        let found = self.worlds.get(at);
        let other_level = at.dimension != self.worlds.0.dimension();
        let linking = |last: &Place| is_linking(last, at);
        let elsewhere = || may_be_elsewhere(self.worlds.0, at);
        let (found, away) = trust(found, self.last.as_ref(), other_level, linking, elsewhere);
        if away {
            self.trusted = true;
        } else {
            self.last = Some(at.clone());
        }
        found
    }

    fn is_loaded(&self, at: &Place) -> bool {
        self.worlds.is_loaded(at)
    }

    fn set(&mut self, at: &Place, mirror: &Mirror) {
        self.worlds.set(at, mirror);
    }
}

/// What is left to do for an errand.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Nothing,
    /// The stack comes out here.
    Out,
    /// This goes to the mirror it came from, with the stack if there is one.
    Answer(Kind),
    /// The stack goes back to this player, whose hand mirror forgets its link.
    Return(u128),
    /// This player hears whether there is a mirror.
    Tell(u128, bool),
}

/// Does what an errand asks of the mirror `at`, which this part holds.
fn work(world: &mut impl Mirrors, at: &Place, kind: Kind, from: &Place) -> Next {
    let mut mirror = match world.get(at) {
        Found::Mirror(mirror) => Some(mirror),
        Found::Nothing | Found::Unreachable => None,
    };
    let is_pair = mirror
        .as_ref()
        .is_some_and(|mirror| mirror.link.as_ref() == Some(from));
    match kind {
        Kind::Arrive if is_pair => Next::Out,
        Kind::Arrive => Next::Answer(Kind::Back),
        Kind::Back | Kind::Unlink => {
            if let Some(mirror) = mirror.as_mut().filter(|_| is_pair) {
                mirror.link = None;
                world.set(at, mirror);
            }
            if kind == Kind::Back {
                Next::Out
            } else {
                Next::Nothing
            }
        }
        Kind::Link if is_pair => Next::Answer(Kind::Linked),
        Kind::Link => {
            // As `restore`: not if it is gone or has a valid link by now.
            if mirror.is_none() || valid_link(world, at).is_some() {
                return Next::Nothing;
            }
            let Found::Mirror(mut mirror) = world.get(at) else {
                return Next::Nothing;
            };
            mirror.link = Some(from.clone());
            world.set(at, &mirror);
            Next::Answer(Kind::Linked)
        }
        Kind::Linked => match mirror {
            _ if is_pair => Next::Nothing,
            Some(mut mirror) if mirror.link.is_none() => {
                mirror.link = Some(from.clone());
                world.set(at, &mirror);
                Next::Nothing
            }
            _ => Next::Answer(Kind::Unlink),
        },
        // The mirror needs no link for a hand mirror.
        Kind::HandArrive(_) if mirror.is_some() => Next::Out,
        Kind::HandArrive(player) => Next::Answer(Kind::HandBack(player)),
        Kind::HandBack(player) => Next::Return(player),
        Kind::Ask(player) => Next::Tell(player, mirror.is_some()),
    }
}

/// Does the errands to the mirrors this part holds. Call it once per tick of the level.
pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    FILE.restore(host.world_data_files(), &ERRANDS);
    ERRANDS.take_over(host, dimension, &SAVED);
    let late = ERRANDS.places(dimension, |errand| errand.since.elapsed() > LOAD_AFTER);
    if !late.is_empty() && aura::keeps_level(host) {
        for pos in late {
            // Refused for the chunks of a region, which does the errand itself.
            if !level.is_loaded(&*host, pos) {
                level.load_chunk(host, Place::new(dimension, pos).chunk());
            }
        }
    }
    let ready = ERRANDS.take_held(dimension, |pos| level.is_loaded(&*host, pos));
    for (pos, errand) in ready {
        run(host, &Place::new(dimension, pos), errand);
    }
    let returned = {
        let held = |at: &Place| at.dimension == dimension && level.is_loaded(&*host, at.pos);
        ERRANDS.take_where(|errand| {
            matches!(errand.kind, Kind::Arrive | Kind::HandArrive(_))
                && errand.since.elapsed() > BACK_AFTER
                && held(&errand.from)
        })
    };
    for errand in returned {
        match (errand.kind, &errand.stack) {
            (Kind::HandArrive(player), Some(stack)) => {
                calls::give_back(host, player, &errand.from, stack);
            }
            (_, Some(stack)) => out(host, &errand.from, stack),
            (_, None) => {}
        }
    }
    // Nobody waits for these any more.
    ERRANDS.take_where(|errand| {
        matches!(errand.kind, Kind::Ask(_)) && errand.since.elapsed() > BACK_AFTER
    });
    // A region writes its chunks at the end of a tick after the server's save, without a hook: what went
    // through a mirror in between must be in the file first.
    if FILE.regions_may_save(Instant::now()) && !aura::keeps_level(host) {
        FILE.keep(host.world_data_files(), &ERRANDS);
    }
}

/// `world_save_start` and `level_save`: the errands are saved with the world. A clean stop saves it after the last
/// tick of every part.
pub fn save(host: &mut dyn ServerHost) {
    FILE.save(host.world_data_files(), &ERRANDS, Instant::now());
}

fn run(host: &mut dyn ServerHost, at: &Place, errand: Errand) {
    let Errand {
        kind, from, stack, ..
    } = errand;
    let next = work(&mut Trusting::new(host), at, kind, &from);
    match (next, stack) {
        (Next::Out, Some(stack)) => out(host, at, &stack),
        (Next::Answer(kind), stack) => post(&from, kind, at.clone(), stack),
        (Next::Return(player), stack) => {
            if let Some(stack) = stack {
                calls::give_back(host, player, at, &stack);
            }
            calls::broken(player, &from);
        }
        (Next::Tell(player, stands), _) => calls::answered(player, at, stands),
        (Next::Out, None) | (Next::Nothing, _) => {}
    }
}

/// The stack comes out of the mirror `at`, or falls where that was.
fn out(host: &mut dyn ServerHost, at: &Place, saved: &Compound) {
    let Some(stack) = ItemStack::from_nbt(&*host, saved) else {
        log::error!("what went to the mirror at {at:?} is no item any more: {saved:?}");
        return;
    };
    if emerge(host, at, stack.clone()).is_some() {
        effects(host, at);
    } else if let Some(level) = host.level(&at.dimension)
        && let Err(error) = level.pop_resource(host, at.pos, stack)
    {
        log::error!("what went to the mirror at {at:?} is lost: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::blocks::removed;
    use tc::magic_mirror::transport;

    /// The mirrors of a level in two parts, of which the one west or east of x = 0 ticks.
    struct Split {
        mirrors: Vec<(Place, Mirror)>,
        east: bool,
        last: Option<Place>,
    }

    impl Mirrors for Split {
        fn get(&mut self, at: &Place) -> Found {
            let found = if self.is_loaded(at) {
                let found = self.mirrors.iter().find(|(place, _)| place == at);
                found.map_or(Found::Nothing, |(_, mirror)| Found::Mirror(mirror.clone()))
            } else {
                Found::Unreachable
            };
            let (found, guessed) = trust(found, self.last.as_ref(), false, |_| false, || true);
            if !guessed {
                self.last = Some(at.clone());
            }
            found
        }

        fn is_loaded(&self, at: &Place) -> bool {
            (at.pos[0] > 0) == self.east
        }

        fn set(&mut self, at: &Place, mirror: &Mirror) {
            assert!(self.is_loaded(at));
            let slot = self.mirrors.iter_mut().find(|(place, _)| place == at);
            slot.unwrap().1 = mirror.clone();
        }
    }

    impl Split {
        fn new(places: &[&Place]) -> Self {
            let mirrors = places.iter().map(|at| ((*at).clone(), Mirror::default()));
            Self {
                mirrors: mirrors.collect(),
                east: false,
                last: None,
            }
        }

        /// In the tick of the part that holds `at`.
        fn work(&mut self, at: &Place, kind: Kind, from: &Place) -> Next {
            self.east = at.pos[0] > 0;
            self.last = None;
            work(self, at, kind, from)
        }

        fn link(&self, at: &Place) -> Option<Place> {
            let found = self.mirrors.iter().find(|(place, _)| place == at);
            found.unwrap().1.link.clone()
        }

        fn pair(&mut self, a: &Place, b: &Place) {
            assert_eq!(self.work(a, Kind::Link, b), Next::Answer(Kind::Linked));
            assert_eq!(self.work(b, Kind::Linked, a), Next::Nothing);
            assert_eq!(self.link(a).as_ref(), Some(b));
            assert_eq!(self.link(b).as_ref(), Some(a));
        }
    }

    fn places() -> [Place; 3] {
        [-20, 20, 40].map(|x| Place::new("test:split", [x, 64, 0]))
    }

    #[test]
    fn a_stack_comes_out_of_the_far_partner() {
        let [west, east, _] = places();
        let mut world = Split::new(&[&west, &east]);
        world.pair(&west, &east);
        // The sender's part takes the pair for valid; the other one knows.
        (world.east, world.last) = (false, None);
        assert_eq!(valid_link(&mut world, &west), Some(east.clone()));
        assert_eq!(world.work(&east, Kind::Arrive, &west), Next::Out);
    }

    #[test]
    fn a_stack_without_a_partner_comes_back_and_the_link_is_forgotten() {
        let [west, east, other] = places();
        for broken in [true, false] {
            let mut world = Split::new(&[&west, &east, &other]);
            world.pair(&west, &east);
            if broken {
                world.mirrors.retain(|(at, _)| *at != east);
            } else {
                world.mirrors[1].1.link = Some(other.clone());
            }
            let next = world.work(&east, Kind::Arrive, &west);
            assert_eq!(next, Next::Answer(Kind::Back));
            assert_eq!(world.work(&west, Kind::Back, &east), Next::Out);
            assert_eq!(world.link(&west), None);
        }
    }

    #[test]
    fn a_broken_mirror_unlinks_its_far_partner_but_not_one_linked_anew() {
        let [west, east, other] = places();
        let mut world = Split::new(&[&west, &east, &other]);
        world.pair(&west, &east);
        assert_eq!(world.work(&west, Kind::Unlink, &other), Next::Nothing);
        assert_eq!(world.link(&west), Some(east.clone()));
        assert_eq!(world.work(&west, Kind::Unlink, &east), Next::Nothing);
        assert_eq!(world.link(&west), None);
    }

    #[test]
    fn a_far_mirror_with_a_link_is_not_taken_over() {
        let [west, east, other] = places();
        let mut world = Split::new(&[&west, &east, &other]);
        world.pair(&west, &east);
        assert_eq!(world.work(&west, Kind::Link, &other), Next::Nothing);
        assert_eq!(world.link(&west), Some(east.clone()));
        // The new mirror broke before the answer came.
        world.mirrors.retain(|(at, _)| *at != east);
        let next = world.work(&east, Kind::Linked, &west);
        assert_eq!(next, Next::Answer(Kind::Unlink));
    }

    #[test]
    fn a_far_mirror_takes_a_hand_mirrors_stack_without_a_link() {
        let [west, east, _] = places();
        let mut world = Split::new(&[&east]);
        assert_eq!(world.work(&east, Kind::Ask(7), &west), Next::Tell(7, true));
        assert_eq!(world.work(&east, Kind::HandArrive(7), &west), Next::Out);
        assert_eq!(world.link(&east), None);
    }

    #[test]
    fn a_hand_mirrors_stack_without_a_mirror_goes_back_to_its_player() {
        let [west, east, _] = places();
        let mut world = Split::new(&[]);
        assert_eq!(world.work(&east, Kind::Ask(7), &west), Next::Tell(7, false));
        let next = world.work(&east, Kind::HandArrive(7), &west);
        assert_eq!(next, Next::Answer(Kind::HandBack(7)));
        let next = world.work(&west, Kind::HandBack(7), &east);
        assert_eq!(next, Next::Return(7));
    }

    /// To, what, from, and the size of the stack.
    type Sent = (Place, Kind, Place, Option<i32>);

    /// Mirrors in two dimensions, of which only those in the one that ticks can be written, and the errands
    /// between them.
    struct Dimensions {
        mirrors: Vec<(Place, Mirror)>,
        ticking: String,
        last: Option<Place>,
        away: bool,
        errands: Vec<Sent>,
        out: Vec<(Place, i32)>,
        vis: i32,
    }

    impl Mirrors for Dimensions {
        fn get(&mut self, at: &Place) -> Found {
            let found = self.mirrors.iter().find(|(place, _)| place == at);
            let found = found.map_or(Found::Nothing, |(_, mirror)| Found::Mirror(mirror.clone()));
            let linking = |last: &Place| {
                let mut errands = self.errands.iter();
                errands.any(|(to, kind, from, _)| to == at && *kind == Kind::Linked && from == last)
            };
            let other_level = at.dimension != self.ticking;
            let (found, away) = trust(found, self.last.as_ref(), other_level, linking, || true);
            if away {
                self.away = true;
            } else {
                self.last = Some(at.clone());
            }
            found
        }

        fn is_loaded(&self, _: &Place) -> bool {
            true
        }

        fn set(&mut self, at: &Place, mirror: &Mirror) {
            assert_eq!(at.dimension, self.ticking, "written from another dimension");
            let slot = self.mirrors.iter_mut().find(|(place, _)| place == at);
            slot.unwrap().1 = mirror.clone();
        }
    }

    impl Dimensions {
        fn new(places: &[&Place]) -> Self {
            Self {
                mirrors: Split::new(places).mirrors,
                ticking: String::new(),
                last: None,
                away: false,
                errands: Vec::new(),
                out: Vec::new(),
                vis: 10,
            }
        }

        fn enter(&mut self, dimension: &str) {
            self.ticking = dimension.to_owned();
            (self.last, self.away) = (None, false);
        }

        /// One tick of a dimension: the errands to it, as `run` does them.
        fn tick(&mut self, dimension: &str) {
            let here = |sent: &mut Sent| sent.0.dimension == dimension;
            let ready: Vec<_> = self.errands.extract_if(.., here).collect();
            for (at, kind, from, stack) in ready {
                self.enter(dimension);
                match (work(self, &at, kind, &from), stack) {
                    (Next::Out, Some(count)) => self.out.push((at, count)),
                    (Next::Answer(kind), stack) => self.errands.push((from, kind, at, stack)),
                    (Next::Nothing, None) => {}
                    other => panic!("{other:?}"),
                }
            }
        }

        fn settle(&mut self) {
            for _ in 0..3 {
                self.tick(OVERWORLD);
                self.tick(NETHER);
            }
            assert!(self.errands.is_empty());
        }

        fn post(&mut self, to: &Place, kind: Kind, from: &Place, stack: Option<i32>) {
            self.errands.push((to.clone(), kind, from.clone(), stack));
        }

        /// A stack thrown into the mirror `at`. False if it stays.
        fn throw(&mut self, at: &Place, count: i32) -> bool {
            self.enter(&at.dimension);
            let sent = transport::send(self, at, count, |world, amount, doit| {
                let enough = world.vis >= amount;
                if enough && doit {
                    world.vis -= amount;
                }
                enough
            });
            if let Some(link) = &sent {
                assert!(self.away, "it must go as an errand");
                self.post(link, Kind::Arrive, at, Some(count));
            }
            sent.is_some()
        }

        fn remove(&mut self, at: &Place) {
            self.mirrors.retain(|(place, _)| place != at);
        }

        fn link(&self, at: &Place) -> Option<Place> {
            let found = self.mirrors.iter().find(|(place, _)| place == at);
            found.unwrap().1.link.clone()
        }
    }

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";

    /// Two at the same coordinates, and another in the nether.
    fn far_places() -> [Place; 3] {
        [(OVERWORLD, 1), (NETHER, 1), (NETHER, 30)].map(|(of, x)| Place::new(of, [x, 64, -3]))
    }

    /// The first two of them linked, by placing the second.
    fn far_pair() -> (Dimensions, [Place; 3]) {
        let places = far_places();
        let [a, b, c] = &places;
        let mut world = Dimensions::new(&[a, b, c]);
        world.post(a, Kind::Link, b, None);
        world.settle();
        assert_eq!(world.link(a).as_ref(), Some(b));
        assert_eq!(world.link(b).as_ref(), Some(a));
        (world, places)
    }

    #[test]
    fn a_stack_goes_to_another_dimension_and_one_comes_back() {
        let (mut world, [a, b, _]) = far_pair();
        assert!(world.throw(&a, 64));
        assert_eq!((world.vis, world.out.len()), (6, 0));
        world.settle();
        assert_eq!(world.out, [(b.clone(), 64)]);
        assert!(world.throw(&b, 32));
        world.settle();
        assert_eq!(world.out, [(b, 64), (a, 32)]);
        assert_eq!(world.vis, 4);
    }

    #[test]
    fn breaking_one_unlinks_the_other_in_its_dimension() {
        let (mut world, [a, b, _]) = far_pair();
        world.remove(&b);
        world.post(&a, Kind::Unlink, &b, None);
        world.settle();
        assert_eq!(world.link(&a), None);
    }

    #[test]
    fn a_stack_stays_if_the_mirror_in_the_other_dimension_is_seen_to_be_gone() {
        let (mut world, [a, b, _]) = far_pair();
        world.remove(&b);
        assert!(!world.throw(&a, 64));
        assert_eq!((world.vis, world.link(&a)), (10, None));
    }

    #[test]
    fn a_stack_on_its_way_to_a_mirror_that_breaks_comes_back_once() {
        let (mut world, [a, b, _]) = far_pair();
        assert!(world.throw(&a, 64));
        world.remove(&b);
        world.settle();
        assert_eq!(world.out, [(a.clone(), 64)]);
        assert_eq!((world.vis, world.link(&a)), (6, None));
    }

    #[test]
    fn a_link_half_made_across_dimensions_counts() {
        let [a, b, c] = far_places();
        let mut world = Dimensions::new(&[&a, &b, &c]);
        world.post(&a, Kind::Link, &b, None);
        world.post(&a, Kind::Link, &c, None);
        world.tick(OVERWORLD);
        // `b` does not know yet, but `a` neither forgets it nor goes to `c`.
        assert_eq!(world.link(&b), None);
        assert_eq!(world.link(&a), Some(b.clone()));
        assert!(world.throw(&a, 1));
        world.settle();
        assert_eq!(world.out, [(b.clone(), 1)]);
        assert_eq!((world.link(&b), world.link(&c)), (Some(a), None));
    }

    #[test]
    fn a_link_that_broke_unheard_gives_way_to_a_new_one() {
        let (mut world, [a, b, c]) = far_pair();
        world.remove(&b);
        world.post(&a, Kind::Link, &c, None);
        world.settle();
        assert_eq!(world.link(&a), Some(c.clone()));
        assert_eq!(world.link(&c), Some(a));
    }

    #[test]
    fn a_saved_errand_keeps_its_player() {
        let [west, east, _] = places();
        let codec = SAVED.codec.as_ref().unwrap();
        for kind in [Kind::HandArrive, Kind::HandBack, Kind::Ask] {
            let kind = kind(u128::MAX - 5);
            let saved = (codec.encode)(&vec![(east.pos, errand(kind, west.clone(), None))]);
            assert_eq!((codec.decode)(&saved.unwrap()).unwrap()[0].1.kind, kind);
        }
    }

    #[test]
    fn errands_are_saved_with_their_stacks_until_their_part_ticks() {
        let [west, east, _] = places();
        let stack: Compound = [("count".into(), Tag::Int(64))].into();
        // Two equal ones are two.
        let [a, b] = [(); 2].map(|()| errand(Kind::Arrive, west.clone(), Some(stack.clone())));
        assert_ne!(a, b);
        let codec = SAVED.codec.as_ref().unwrap();
        let encoded = (codec.encode)(&vec![(east.pos, a.clone()), (east.pos, b.clone())]);
        let decoded = (codec.decode)(&encoded.unwrap()).unwrap();
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[1].1.stack, Some(stack));
        assert_eq!(decoded[1].1.kind, Kind::Arrive);
        assert_eq!(decoded[1].1.from, west);
        removed::tests::saved_until_its_part_ticks(&SAVED, a, b);
    }

    #[test]
    fn errands_an_older_version_saved_with_the_level_are_taken_over_once() {
        let [west, east, _] = places();
        let sent = errand(Kind::Arrive, west, None);
        let mut level = Attachments::default();
        removed::save(&mut level, &SAVED, east.pos, sent.clone());
        let errands = Removed::new();
        for _ in 0..2 {
            errands.take_over(&mut level, &east.dimension, &SAVED);
        }
        let all = errands.all();
        assert_eq!(all, [(east.dimension.clone(), east.pos, sent)]);
        errands.clear();
        errands.take_over(&mut level, &east.dimension, &SAVED);
        assert!(errands.all().is_empty());
    }

    #[test]
    fn a_stack_that_waited_is_taken_back_once() {
        let [west, east, _] = places();
        let errands = Removed::new();
        errands.push(&east.dimension, east.pos, errand(Kind::Arrive, west, None));
        assert_eq!(errands.places(&east.dimension, |_| true), [east.pos]);
        assert!(errands.take_where(|_| false).is_empty());
        assert_eq!(errands.take_where(|_| true).len(), 1);
        assert!(errands.places(&east.dimension, |_| true).is_empty());
    }
}
