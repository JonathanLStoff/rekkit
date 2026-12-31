//! How fluid runs through tanks (`TileEntityTank`): up a column, down into the tank below, and to
//! the same height in the four beside.

pub use rekkit_core::fluid::{FluidStack, FluidTank};

pub const BUCKET: u32 = 1000;

/// What a tank holds, by the setting `tanks.bucketsPerTank`.
pub fn capacity(buckets: i32) -> u32 {
    u32::try_from(buckets)
        .unwrap_or(1)
        .max(1)
        .saturating_mul(BUCKET)
}

/// A tank from what was saved of one; what cannot be is left out or cut to what fits.
pub fn stored(fluid: &str, amount: i64, capacity: u32) -> FluidTank {
    let mut tank = FluidTank::new(capacity);
    let amount = u32::try_from(amount.clamp(0, i64::from(capacity))).unwrap_or(0);
    if !fluid.is_empty() && amount > 0 {
        tank.contents = Some(FluidStack::new(fluid, amount));
    }
    tank
}

/// Whether `fluid` may go in, room or not.
pub fn accepts(tank: &FluidTank, fluid: &str) -> bool {
    tank.fluid_id().is_none_or(|held| held == fluid)
}

fn holds(tank: &FluidTank, fluid: &str) -> bool {
    tank.fluid_id() == Some(fluid)
}

/// What the column (the tank asked, then those above it) could hold and holds of `fluid`.
pub fn column_size(column: &[FluidTank], fluid: &str) -> u32 {
    let open = column.iter().take_while(|tank| accepts(tank, fluid));
    open.fold(0, |sum, tank| sum.saturating_add(tank.capacity_mb))
}

pub fn column_amount(column: &[FluidTank]) -> u32 {
    let Some(fluid) = column.first().and_then(FluidTank::fluid_id) else {
        return 0;
    };
    let full = column.iter().take_while(|tank| holds(tank, fluid));
    full.fold(0, |sum, tank| sum.saturating_add(tank.amount_mb()))
}

/// Fills a column from the tank asked upwards, to the first with another fluid. What went in.
pub fn fill_column(column: &mut [FluidTank], fluid: &str, mb: u32) -> u32 {
    let mut left = mb;
    for tank in column {
        if left == 0 || !accepts(tank, fluid) {
            break;
        }
        left -= tank.fill(FluidStack::new(fluid, left), true);
    }
    mb - left
}

/// Drains a column from the top down to the tank asked. What came out.
pub fn drain_column(column: &mut [FluidTank], fluid: &str, mb: u32) -> u32 {
    let joined = column.iter().take_while(|tank| holds(tank, fluid)).count();
    let mut left = mb;
    for tank in column[..joined].iter_mut().rev() {
        left -= tank.drain(left, true).map_or(0, |came| came.amount_mb);
    }
    mb - left
}

/// Lets `own` run into the tank below it. True when some did.
pub fn fall(own: &mut FluidTank, below: &mut FluidTank) -> bool {
    let Some(contents) = own.contents.clone() else {
        return false;
    };
    let sunk = below.fill(contents, true);
    own.drain(sunk, true);
    sunk > 0
}

/// Brings `own` and those beside it that take its fluid to one height. A tank within 1 mB of it
/// stays as it is, and `own` keeps what does not divide. The original's may then hold a few mB more
/// than fit; here they go back to those beside it, so that no reader meets an overfull tank.
pub fn balance(own: &mut FluidTank, beside: &mut [&mut FluidTank], threshold: i32) {
    let Some(contents) = own.contents.clone() else {
        return;
    };
    let mut beside: Vec<_> = beside
        .iter_mut()
        .filter(|tank| accepts(tank, &contents.fluid_id))
        .collect();
    if beside.is_empty() {
        return;
    }
    // As many as five tanks of any size.
    let mut sum = u64::from(contents.amount_mb);
    sum += beside.iter().map(|t| u64::from(t.amount_mb())).sum::<u64>();
    let share = (sum / (beside.len() as u64 + 1)) as u32;
    let threshold = u32::try_from(threshold).unwrap_or(0);
    if share.abs_diff(contents.amount_mb) < threshold {
        return;
    }
    for tank in &mut beside {
        if tank.amount_mb().abs_diff(share) > 1 {
            ***tank = stored(&contents.fluid_id, share.into(), tank.capacity_mb);
        }
        sum -= u64::from(tank.amount_mb());
    }
    let over = sum.saturating_sub(u64::from(own.capacity_mb));
    *own = stored(&contents.fluid_id, (sum - over) as i64, own.capacity_mb);
    let mut over = u32::try_from(over).unwrap_or(u32::MAX);
    for tank in &mut beside {
        if over == 0 {
            break;
        }
        over -= tank.fill(FluidStack::new(contents.fluid_id.clone(), over), true);
    }
}

/// What a comparator reads: 1 at least for a tank with anything in it.
pub fn comparator(tank: &FluidTank) -> u8 {
    if tank.amount_mb() == 0 {
        return 0;
    }
    let level = u64::from(tank.amount_mb()) * 15 / u64::from(tank.capacity_mb.max(1));
    level.clamp(1, 15) as u8
}

/// When a tank has to look at its fluid, and when others are told of it.
#[derive(Debug, Default)]
pub struct Rhythm {
    seen: Option<FluidTank>,
    /// What comparators and the light were last told: the signal and the fluid.
    told: Option<(u8, Option<String>)>,
    forced: bool,
    unsent: bool,
    unsaid: bool,
    since_sent: u32,
    since_said: u32,
}

/// Whom a tank tells of its contents in this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Due {
    pub comparators: bool,
    pub light: bool,
    pub clients: bool,
    pub neighbours: bool,
}

impl Rhythm {
    const SEND_AFTER: u32 = 8;
    const SAY_AFTER: u32 = 20;

    /// `seed` keeps tanks placed together from telling in the same tick.
    pub fn new(seed: u32) -> Self {
        Self {
            since_sent: seed % Self::SEND_AFTER,
            since_said: seed % Self::SAY_AFTER,
            ..Self::default()
        }
    }

    /// Something beside the tank changed: it looks again.
    pub fn force(&mut self) {
        self.forced = true;
    }

    /// A tick in which the tank holds `now`, whoever put it there.
    pub fn tick(&mut self, now: &FluidTank) -> Due {
        if self.seen.as_ref() != Some(now) {
            self.changed(now);
            self.forced = true;
        }
        self.since_sent += 1;
        self.since_said += 1;
        let tell = (comparator(now), now.fluid_id().map(str::to_owned));
        let mut due = Due::default();
        if self.told.as_ref() != Some(&tell) {
            let before = self.told.replace(tell);
            let now = self.told.as_ref();
            due.comparators = before.as_ref().map(|b| b.0) != now.map(|n| n.0);
            due.light = before.map(|b| b.1) != now.map(|n| n.1.clone());
        }
        if self.unsent && self.since_sent > Self::SEND_AFTER {
            (self.unsent, self.since_sent) = (false, 0);
            due.clients = true;
        }
        if self.unsaid && self.since_said > Self::SAY_AFTER {
            (self.unsaid, self.since_said) = (false, 0);
            due.neighbours = true;
        }
        due
    }

    /// Whether the fluid may have somewhere to run to; asked once for each reason.
    pub fn looks(&mut self) -> bool {
        std::mem::take(&mut self.forced)
    }

    /// The tank let its fluid run and holds `now`. What came to rest beside it needs no new look,
    /// what `fell` does: the tank below may run on and have room again.
    pub fn ran(&mut self, now: &FluidTank, fell: bool) {
        if self.seen.as_ref() != Some(now) {
            self.changed(now);
        }
        self.forced |= fell;
    }

    fn changed(&mut self, now: &FluidTank) {
        self.seen = Some(now.clone());
        (self.unsent, self.unsaid) = (true, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XP: &str = "openblocks:xpjuice";
    const WATER: &str = "minecraft:water";

    fn tank(fluid: &str, mb: i64) -> FluidTank {
        stored(fluid, mb, 16_000)
    }

    fn amounts(tanks: &[FluidTank]) -> Vec<u32> {
        tanks.iter().map(FluidTank::amount_mb).collect()
    }

    #[test]
    fn a_save_is_cut_to_what_fits() {
        assert_eq!(capacity(16), 16_000);
        assert_eq!((capacity(0), capacity(-4)), (1000, 1000));
        assert_eq!(tank(XP, 99_999).amount_mb(), 16_000);
        for (fluid, mb) in [(XP, 0), (XP, -5), ("", 500)] {
            assert_eq!(tank(fluid, mb).contents, None);
        }
    }

    #[test]
    fn a_fill_goes_up_and_stops_at_another_fluid() {
        let mut column = [tank(XP, 15_500), tank("", 0), tank(WATER, 10), tank("", 0)];
        assert_eq!(fill_column(&mut column, XP, 1000), 1000);
        assert_eq!(amounts(&column), [16_000, 500, 10, 0]);
        assert_eq!(fill_column(&mut column, XP, 50_000), 15_500);
        assert_eq!(fill_column(&mut column, WATER, 1000), 0);
        assert_eq!(column_size(&column, XP), 32_000);
        assert_eq!(column_size(&column, WATER), 0);
        assert_eq!(column_amount(&column), 32_000);
    }

    #[test]
    fn a_drain_takes_the_top_first() {
        let mut column = [tank(XP, 16_000), tank(XP, 100), tank("", 0), tank(XP, 7)];
        assert_eq!(drain_column(&mut column, XP, 140), 140);
        assert_eq!(amounts(&column), [15_960, 0, 0, 7]);
        assert_eq!(drain_column(&mut column, WATER, 140), 0);
        assert_eq!(drain_column(&mut column, XP, 99_999), 15_960);
        assert_eq!(column_amount(&column), 0);
    }

    #[test]
    fn falls_into_the_room_below() {
        let (mut own, mut below) = (tank(XP, 1000), tank(XP, 15_700));
        assert!(fall(&mut own, &mut below));
        assert_eq!((own.amount_mb(), below.amount_mb()), (700, 16_000));
        assert!(!fall(&mut own, &mut below));
        assert!(!fall(&mut own, &mut tank(WATER, 1)));
        assert!(fall(&mut own, &mut tank("", 0)));
        assert_eq!(own.contents, None);
    }

    #[test]
    fn balances_with_those_that_take_its_fluid() {
        let mut own = tank(XP, 1001);
        let [mut a, mut b, mut c, mut d] = [tank("", 0), tank("", 0), tank(WATER, 9), tank(XP, 0)];
        balance(&mut own, &mut [&mut a, &mut b, &mut c, &mut d], 0);
        assert_eq!(own.amount_mb(), 251);
        assert_eq!(amounts(&[a, b, c, d]), [250, 250, 9, 250]);
    }

    #[test]
    fn a_small_difference_is_left() {
        let (mut own, mut beside) = (tank(XP, 1000), tank(XP, 900));
        balance(&mut own, &mut [&mut beside], 51);
        assert_eq!(own.amount_mb(), 1000);
        balance(&mut own, &mut [&mut beside], 50);
        assert_eq!((own.amount_mb(), beside.amount_mb()), (950, 950));
        let (mut own, mut beside) = (tank(XP, 1), tank("", 0));
        balance(&mut own, &mut [&mut beside], 0);
        assert_eq!((own.amount_mb(), beside.amount_mb()), (1, 0));
    }

    #[test]
    fn balancing_loses_nothing_and_comes_to_rest() {
        let mut tanks: Vec<_> = [16_000, 3, 0, 777, 12_345].map(|mb| tank(XP, mb)).into();
        for round in 0..40 {
            let at = round % 5;
            let mut own = tanks[at].clone();
            let mut beside: Vec<_> = tanks
                .iter_mut()
                .enumerate()
                .filter(|(i, _)| i.abs_diff(at) == 1)
                .map(|(_, tank)| tank)
                .collect();
            balance(&mut own, &mut beside, 0);
            tanks[at] = own;
        }
        let mbs = amounts(&tanks);
        assert_eq!(mbs.iter().sum::<u32>(), 29_125);
        assert!(mbs.iter().all(|mb| mb.abs_diff(5825) < 60), "{mbs:?}");
    }

    #[test]
    fn what_a_full_tank_has_no_room_for_goes_back() {
        // The share is 15 998 and 4 mB do not divide, so 16 002 would be left.
        let mut own = tank(XP, 16_000);
        let mut beside = [15_998, 15_998, 15_998, 16_000].map(|mb| tank(XP, mb));
        balance(&mut own, &mut beside.iter_mut().collect::<Vec<_>>(), 0);
        assert_eq!(own.amount_mb(), 16_000);
        assert_eq!(amounts(&beside), [16_000, 15_998, 15_998, 15_998]);
    }

    /// Groups of tanks filled to the brim bucket by bucket, each at a drawn place, while they run
    /// as in the world.
    #[test]
    fn a_group_filled_to_the_brim_loses_nothing() {
        let block = |[a, b, c]: [i32; 3]| -> Vec<[i32; 3]> {
            let plane = move |x| (0..b).flat_map(move |y| (0..c).map(move |z| [x, y, z]));
            (0..a).flat_map(plane).collect()
        };
        let plus = vec![[0; 3], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
        let shapes = [
            plus,
            block([3, 1, 3]),
            block([3, 1, 1]),
            block([2, 2, 2]),
            block([3, 2, 3]),
        ];
        let mut seed = 1_u32;
        let mut draw = |of: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize % of
        };
        for (places, threshold) in shapes.iter().flat_map(|s| [(s, 0), (s, 10)]) {
            let at = |[x, y, z]: [i32; 3]| places.iter().position(|place| *place == [x, y, z]);
            let mut tanks: Vec<_> = places.iter().map(|_| tank("", 0)).collect();
            let mut poured = 0;
            for _ in 0..places.len() * 16 + 4 {
                let [x, y, z] = places[draw(places.len())];
                let up: Vec<_> = (y..).map_while(|y| at([x, y, z])).collect();
                let mut column: Vec<_> = up.iter().map(|&i| tanks[i].clone()).collect();
                poured += fill_column(&mut column, XP, BUCKET);
                for (i, tank) in up.into_iter().zip(column) {
                    tanks[i] = tank;
                }
                for _ in 0..20 {
                    for (i, &[x, y, z]) in places.iter().enumerate() {
                        let mut own = tanks[i].clone();
                        if let Some(below) = at([x, y - 1, z]) {
                            fall(&mut own, &mut tanks[below]);
                        }
                        let sides = [[x, y, z - 1], [x, y, z + 1], [x + 1, y, z], [x - 1, y, z]];
                        let sides: Vec<_> = sides.into_iter().filter_map(at).collect();
                        let beside = tanks.iter_mut().enumerate();
                        let beside = beside.filter(|(i, _)| sides.contains(i));
                        let mut beside: Vec<_> = beside.map(|(_, tank)| tank).collect();
                        balance(&mut own, &mut beside, threshold);
                        tanks[i] = own;
                    }
                    assert_eq!(amounts(&tanks).iter().sum::<u32>(), poured);
                }
            }
            assert!(tanks.iter().all(|tank| tank.amount_mb() <= 16_000));
        }
    }

    #[test]
    fn a_comparator_reads_one_from_the_first_drop() {
        let read = |mb| comparator(&tank(XP, mb));
        assert_eq!(
            [0, 1, 1000, 8000, 15_999, 16_000].map(read),
            [0, 1, 1, 7, 14, 15]
        );
    }

    #[test]
    fn looks_once_for_each_reason() {
        let mut rhythm = Rhythm::new(0);
        rhythm.tick(&tank("", 0));
        assert!(rhythm.looks() && !rhythm.looks());
        rhythm.tick(&tank("", 0));
        assert!(!rhythm.looks());
        rhythm.tick(&tank(XP, 1000));
        assert!(rhythm.looks());
        rhythm.ran(&tank(XP, 200), false);
        rhythm.tick(&tank(XP, 200));
        assert!(!rhythm.looks());
        rhythm.ran(&tank(XP, 100), true);
        assert!(rhythm.looks());
        rhythm.force();
        assert!(rhythm.looks());
    }

    #[test]
    fn tells_comparators_at_once_and_the_others_in_their_time() {
        let mut rhythm = Rhythm::new(0);
        let first = rhythm.tick(&tank("", 0));
        assert!(first.comparators && first.light && !first.clients);
        let full = tank(XP, 1000);
        let due = rhythm.tick(&full);
        assert!(due.comparators && due.light);
        let ticks: Vec<Due> = (3..=30).map(|_| rhythm.tick(&full)).collect();
        let when = |told: fn(&Due) -> bool| -> Vec<usize> {
            let told = ticks.iter().enumerate().filter(|(_, due)| told(due));
            told.map(|(i, _)| i + 3).collect()
        };
        assert_eq!(when(|d| d.comparators || d.light), []);
        assert_eq!(when(|d| d.clients), [9]);
        assert_eq!(when(|d| d.neighbours), [21]);
    }
}
