//! What a mini me does (`EntityMiniMe`'s tasks). The game's own goals swim, wander and look around;
//! the two of the mod run in its tick and not as goals: the engine gives a mob none of those when it
//! builds it on another thread, as it may for a loaded chunk.

use mod_api::*;
use ox::egg::mini_me_ai::{
    FLOWERS, LAST_STEPS, SPEED, TRIES, block_middle, breaks, cell, may_look, may_start, reaches,
    sees, walks_on,
};
use rekkit_hooks::game::Game;

use super::mini_me::Kept;

const STAND_IN: u128 = 0x6f70_656e_626c_4f63_8b73_6d69_6e69_6d65;
const SPREAD: f64 = 0.0133;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Aim {
    Owner(u128),
    Block([i32; 3]),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Will {
    aim: Option<Aim>,
    last_steps: i32,
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Its goals of the game, with the original's numbers. The original asked its tasks every third
/// tick, the game asks every second one.
fn idle_goals() -> [(i32, GoalSpec); 3] {
    [
        (
            4,
            GoalSpec::Stroll {
                speed: SPEED,
                interval: 360,
                water_avoiding: Some(0.0),
                swim: false,
                flying: false,
            },
        ),
        (
            5,
            GoalSpec::LookAtPlayer {
                range: 6.0,
                probability: SPREAD as f32,
                only_horizontal: false,
                mobs: false,
                only: None,
            },
        ),
        (6, GoalSpec::RandomLookAround),
    ]
}

/// Takes the wolf's goals out, which come with every load and every `/data merge`, and the idle ones
/// while it is after something: only one task of the original may move it.
fn set_goals(host: &mut dyn ServerHost, mob: MobRef, is_idle: bool) {
    let float = (1, GoalSpec::Float);
    let idle = idle_goals();
    let wanted: Vec<&(i32, GoalSpec)> = if is_idle {
        std::iter::once(&float).chain(&idle).collect()
    } else {
        vec![&float]
    };
    let has = mob.goals(&*host).unwrap_or_default();
    let is_wanted = |goal: &MobGoalEntry| {
        let mut wanted = wanted.iter();
        wanted.any(|(priority, spec)| goal.id == spec.id() && goal.priority == *priority)
    };
    if has.len() == wanted.len() && has.iter().all(is_wanted) {
        return;
    }
    for goal in &has {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(&*host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }
    for (priority, spec) in wanted {
        mob.add_goal(host, *priority, spec);
    }
}

pub fn tick(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    mob: MobRef,
    age: i32,
    kept: &Kept,
    will: &mut Will,
) -> Option<()> {
    if mob.no_ai(&*host) == Some(true) {
        return None;
    }
    let at = entity.position(&*host)?;
    let level = entity.level(&*host)?;
    let me = Me {
        entity,
        mob,
        level,
        at,
    };
    if will.aim.is_none() && may_start(age) && me.is_done(&*host) {
        will.aim = me.find(host, kept);
        will.last_steps = 0;
    }
    if let Some(aim) = will.aim
        && !me.pursue(host, aim, &mut will.last_steps)
    {
        mob.stop(host);
        will.aim = None;
    }
    set_goals(host, mob, will.aim.is_none());
    None
}

struct Me {
    entity: EntityRef,
    mob: MobRef,
    level: LevelRef,
    at: [f64; 3],
}

impl Me {
    fn is_done(&self, host: &dyn ServerHost) -> bool {
        self.mob.is_done(host) != Some(false)
    }

    /// What it goes for now, with the way to it begun.
    fn find(&self, host: &mut dyn ServerHost, kept: &Kept) -> Option<Aim> {
        let owner = kept.owner.as_ref().map(|owner| owner.id);
        let owner = owner.filter(|_| kept.cooldown <= 0);
        let aim = match owner.filter(|&owner| self.sees_owner(&*host, owner)) {
            Some(owner) => Aim::Owner(owner),
            None => Aim::Block(self.look_for_block(host)?),
        };
        let to = self.place_of(&*host, aim)?;
        let begun = self.mob.move_to(host, to, SPEED);
        (begun || walks_on(self.at, to)).then_some(aim)
    }

    /// Whether the owner is there to be lifted: they ride nothing.
    fn sees_owner(&self, host: &dyn ServerHost, owner: u128) -> bool {
        let near = || {
            let own = self.entity.bounding_box(host)?;
            Some(sees(
                own,
                self.owner(host, owner)?.entity().bounding_box(host)?,
            ))
        };
        near().unwrap_or(false)
    }

    fn owner(&self, host: &dyn ServerHost, owner: u128) -> Option<PlayerRef> {
        let player = host.player(owner)?;
        let body = player.entity();
        let is_free = body.vehicle(host).is_none()
            && body.is_alive(host) == Some(true)
            && player.is_spectator(host) != Some(true)
            && player.level(host)?.dimension() == self.level.dimension();
        is_free.then_some(player)
    }

    fn look_for_block(&self, host: &mut dyn ServerHost) -> Option<[i32; 3]> {
        let time = self.level.game_time(&*host)?;
        if !may_look(time, self.entity.id()) {
            return None;
        }
        let cells: Vec<_> = self.level.with_random(host, |random| {
            let mut roll = |below| random.next_int_bound(below).unwrap_or(0);
            (0..TRIES).map(|_| cell(self.at, &mut roll)).collect()
        })?;
        let mut cells = cells.into_iter();
        cells.find(|&cell| self.may_break(&*host, cell))
    }

    fn may_break(&self, host: &dyn ServerHost, cell: [i32; 3]) -> bool {
        self.level.is_loaded(host, cell)
            && self.level.block(host, cell).is_some_and(|block| {
                let is_flower = host.block_in_tag(block, FLOWERS) == Some(true);
                breaks(&block.id(host), is_flower)
            })
    }

    /// Where what it goes for is. None when that is no longer to be had.
    fn place_of(&self, host: &dyn ServerHost, aim: Aim) -> Option<[f64; 3]> {
        match aim {
            Aim::Owner(owner) => self.owner(host, owner)?.entity().position(host),
            Aim::Block(cell) => self.may_break(host, cell).then(|| block_middle(cell)),
        }
    }

    /// False when it is over, one way or the other.
    fn pursue(&self, host: &mut dyn ServerHost, aim: Aim, last_steps: &mut i32) -> bool {
        let Some(to) = self.place_of(&*host, aim) else {
            return false;
        };
        if reaches(self.at, to) {
            let is_over = match aim {
                Aim::Owner(owner) => self.lift(host, owner),
                Aim::Block(cell) => self.break_block(host, cell),
            };
            if is_over {
                return false;
            }
        }
        if !self.is_done(&*host) {
            *last_steps = 0;
            return true;
        }
        // The game's path ends in the block before: the rest is one straight step.
        *last_steps += 1;
        if *last_steps > LAST_STEPS || !walks_on(self.at, to) {
            return false;
        }
        let _ = self.mob.set_wanted_position(host, to, SPEED);
        true
    }

    fn lift(&self, host: &mut dyn ServerHost, owner: u128) -> bool {
        let Some(player) = self.owner(&*host, owner) else {
            return true;
        };
        player.entity().start_riding(host, self.entity, false)
    }

    /// Breaks it as a player would who may, and leaves what it drops. True when it is gone.
    fn break_block(&self, host: &mut dyn ServerHost, cell: [i32; 3]) -> bool {
        let Some(stand_in) = host.fake_player(self.level, STAND_IN, "[OpenBlocks]") else {
            return true;
        };
        let may = stand_in.may_interact(&*host, cell) == Some(true)
            && stand_in.break_canceled(host, cell) == Some(false);
        stand_in.remove_fake(host);
        if !may {
            // It tries again until its way ends, as the original's does.
            return false;
        }
        let mut game = Game::at(host, self.level);
        let drops = game.block_drops(cell);
        if game.set_block(cell, "minecraft:air") {
            for stack in drops {
                game.pop_resource(cell, stack);
            }
        }
        true
    }
}
