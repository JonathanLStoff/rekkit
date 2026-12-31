pub const GRACE_TICKS: u32 = 10;

pub const COOLDOWN: u64 = 5;

pub const SHOT_WATTS: f64 = 10.0;

pub const AIM_TOLERANCE: f32 = 10.0;

const BASE_RANGE: f64 = 15.0;
const RANGE_PER_UPGRADE: f64 = 10.0;

pub fn detect_range(capacity_upgrades: u32) -> f64 {
    BASE_RANGE + RANGE_PER_UPGRADE * f64::from(capacity_upgrades)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Player,

    Animal,

    Mob,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: u64,

    pub pos: [f64; 3],

    pub eye: [f64; 3],
    pub kind: Kind,

    pub dead: bool,

    pub invulnerable: bool,

    pub creative: bool,

    pub authorised: bool,

    pub seen: bool,

    pub attacking: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sentry {
    pub pos: [f64; 3],

    pub range: f64,

    pub platform: bool,
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

impl Sentry {
    pub fn is_valid(&self, b: &Body) -> bool {
        if b.dead
            || b.invulnerable
            || b.kind == Kind::Animal
            || !b.seen
            || distance(b.pos, self.pos) >= self.range
        {
            return false;
        }
        !(b.kind == Kind::Player && (b.creative || (self.platform && b.authorised)))
    }

    pub fn search(&self, world: &[Body]) -> Option<u64> {
        let attacker = world
            .iter()
            .filter(|p| self.platform && p.kind == Kind::Player && p.authorised)
            .filter_map(|p| p.attacking)
            .find_map(|id| {
                world
                    .iter()
                    .find(|b| b.id == id)
                    .filter(|b| self.is_valid(b))
            });
        attacker
            .or_else(|| {
                world
                    .iter()
                    .filter(|b| self.is_valid(b))
                    .min_by(|a, b| distance(a.pos, self.pos).total_cmp(&distance(b.pos, self.pos)))
            })
            .map(|b| b.id)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Task {
    #[default]
    Search,
    Kill,
    Repeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Idle,

    Aim(u64),

    Fire(u64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Supply {
    pub watts: f64,

    pub ammo: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Targeting {
    pub target: Option<u64>,
    task: Task,

    waited: u32,
}

impl Targeting {
    pub fn tick(
        &mut self,
        sentry: &Sentry,
        world: &[Body],
        now: u64,
        supply: Supply,
        aimed: impl Fn(u64) -> bool,
    ) -> Step {
        match self.task {
            Task::Search => {
                self.search(sentry, world);
                self.task = Task::Kill;
                Step::Idle
            }
            Task::Kill => self.kill(sentry, world, now, supply, aimed),
            Task::Repeat => {
                self.task = Task::Search;
                Step::Idle
            }
        }
    }

    fn search(&mut self, sentry: &Sentry, world: &[Body]) {
        if !self.target_valid(sentry, world) {
            self.target = sentry.search(world);
        }
    }

    fn kill(
        &mut self,
        sentry: &Sentry,
        world: &[Body],
        now: u64,
        supply: Supply,
        aimed: impl Fn(u64) -> bool,
    ) -> Step {
        self.search(sentry, world);
        match self.target {
            Some(id) if self.target_valid(sentry, world) => {
                self.waited = 0;
                self.task = Task::Repeat;
                weapon(sentry, id, now, supply, aimed)
            }
            _ if self.waited < GRACE_TICKS => {
                self.waited += 1;
                Step::Idle
            }
            _ => {
                self.target = None;
                self.waited = 0;
                self.task = Task::Repeat;
                Step::Idle
            }
        }
    }

    fn target_valid(&self, sentry: &Sentry, world: &[Body]) -> bool {
        self.target
            .is_some_and(|id| world.iter().any(|b| b.id == id && sentry.is_valid(b)))
    }
}

fn weapon(sentry: &Sentry, id: u64, now: u64, supply: Supply, aimed: impl Fn(u64) -> bool) -> Step {
    if !sentry.platform {
        Step::Idle
    } else if !aimed(id) {
        Step::Aim(id)
    } else if now.is_multiple_of(COOLDOWN) && supply.watts >= SHOT_WATTS && supply.ammo {
        Step::Fire(id)
    } else {
        Step::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentry(platform: bool) -> Sentry {
        Sentry {
            pos: [0.0; 3],
            range: detect_range(0),
            platform,
        }
    }

    fn body(id: u64, x: f64, kind: Kind) -> Body {
        Body {
            id,
            pos: [x, 0.0, 0.0],
            eye: [x, 0.0, 0.0],
            kind,
            dead: false,
            invulnerable: false,
            creative: false,
            authorised: false,
            seen: true,
            attacking: None,
        }
    }

    #[test]
    fn range_is_15_plus_10_per_upgrade_and_exclusive() {
        assert_eq!(detect_range(0), 15.0);
        assert_eq!(detect_range(2), 35.0);
        assert!(sentry(true).is_valid(&body(1, 14.9, Kind::Mob)));
        assert!(!sentry(true).is_valid(&body(1, 15.0, Kind::Mob)));
    }

    #[test]
    fn attacker_of_an_authorised_player_comes_first_only_with_a_platform() {
        let mut player = body(1, 5.0, Kind::Player);
        player.authorised = true;
        player.attacking = Some(3);
        let world = [player, body(2, 2.0, Kind::Mob), body(3, 9.0, Kind::Mob)];
        assert_eq!(sentry(true).search(&world), Some(3));
        assert_eq!(sentry(false).search(&world), Some(2));
    }

    #[test]
    fn animals_creative_and_authorised_players_are_never_targets() {
        let mut creative = body(2, 1.0, Kind::Player);
        creative.creative = true;
        let mut user = body(3, 1.0, Kind::Player);
        user.authorised = true;
        assert!(!sentry(true).is_valid(&body(1, 1.0, Kind::Animal)));
        assert!(!sentry(true).is_valid(&creative));
        assert!(!sentry(true).is_valid(&user));
        assert!(sentry(false).is_valid(&user));
    }

    #[test]
    fn without_a_target_the_kill_holds_ten_ticks_then_moves_on() {
        let s = sentry(true);
        let supply = Supply {
            watts: 100.0,
            ammo: true,
        };
        let mut t = Targeting::default();
        assert_eq!(t.tick(&s, &[], 0, supply, |_| false), Step::Idle);
        for now in 1..=GRACE_TICKS as u64 {
            t.tick(&s, &[], now, supply, |_| false);
            assert_eq!(t.task, Task::Kill);
        }
        t.tick(&s, &[], 11, supply, |_| false);
        assert_eq!(t.task, Task::Repeat);
    }

    #[test]
    fn a_valid_target_is_turned_to_then_shot_on_the_cooldown() {
        let s = sentry(true);
        let world = [body(7, 4.0, Kind::Mob)];
        let supply = Supply {
            watts: SHOT_WATTS,
            ammo: true,
        };
        let mut t = Targeting::default();
        let steps: Vec<(u64, Step)> = (0..12)
            .map(|now| (now, t.tick(&s, &world, now, supply, |_| false)))
            .collect();
        assert!(steps.iter().any(|(_, st)| *st == Step::Aim(7)));
        assert!(!steps.iter().any(|(_, st)| matches!(st, Step::Fire(_))));

        let mut t = Targeting::default();
        let fired: Vec<u64> = (0..20)
            .filter(|&now| t.tick(&s, &world, now, supply, |_| true) == Step::Fire(7))
            .collect();
        assert!(!fired.is_empty());
        assert!(fired.iter().all(|now| now.is_multiple_of(COOLDOWN)));
    }
}
