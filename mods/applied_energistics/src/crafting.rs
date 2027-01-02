//! What a network was asked to craft, and how it goes about it (`CraftRequest` and its kinds, and the crafting part
//! of `TileController`). A request that lacks something asks for it first and waits.

use crate::assembler::Pos;
use crate::item::{add, Item, Stack};
use std::collections::{HashMap, HashSet, VecDeque};

/// An encoded pattern in the network.
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub grid: [Option<Item>; 9],
    pub output: Stack,
    pub place: Place,
}

/// Who works by a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A chamber, by its number.
    Chamber(usize),
    /// An interface hands the ingredients to its neighbours and waits for the result.
    Interface(Pos),
}

impl Pattern {
    /// What it takes, each item once.
    pub fn needs(&self) -> Vec<Stack> {
        let mut needs = Vec::new();
        for item in self.grid.iter().flatten() {
            add(&mut needs, &item.many(1));
        }
        needs
    }
}

/// The network as crafting sees it.
pub trait Network {
    fn patterns(&self) -> &[Pattern];
    /// Takes a processor of the chamber.
    fn start(&mut self, chamber: usize) -> bool;
    /// Crafts once from the stored items and stores the result; `Err`: what was lacking (nothing when there was no
    /// power or no space).
    fn make(&mut self, pattern: usize) -> Result<(), Vec<Stack>>;
    fn count(&mut self, item: &Item) -> i64;
    /// Takes up to this many, and says how many.
    fn take(&mut self, item: &Item, count: i64) -> i64;
    fn put_back(&mut self, item: &Item, count: i64);
    fn can_push(&mut self, to: Pos, stack: &Stack) -> bool;
    /// Hands them to a neighbour of the interface or bus, and says how many went.
    fn push(&mut self, to: Pos, stack: &Stack) -> i64;
    fn power(&mut self, units: f32) -> bool;
}

/// Units for one item handed out.
const PUSH_POWER: f32 = 2.0;
/// Stacks one request hands out in one go.
const PUSHES: usize = 17;
/// How often one request is tried in a tick.
const TRIES: usize = 65;

type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// The list of who asked.
    List,
    Make,
    /// To be handed to the neighbours of a block; `craft`: what is lacking is crafted.
    Push {
        to: Pos,
        craft: bool,
    },
    /// Will come from outside.
    Await,
    /// Nobody knows how to make it.
    Missing,
}

#[derive(Debug, Clone)]
struct Request {
    kind: Kind,
    item: Item,
    left: i64,
    waits_for: Vec<Id>,
    parent: Option<Id>,
}

/// What the crafting monitor shows of a job.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Job {
    pub left: i64,
    pub steps: Vec<Stack>,
    pub missing: Vec<Stack>,
}

#[derive(Debug, Default)]
pub struct Crafting {
    requests: HashMap<Id, Request>,
    last: Id,
    queue: VecDeque<Id>,
    waiting: Vec<Id>,
    /// Who asked: the network's own list, and one for each block that asks by itself.
    lists: HashMap<Option<Pos>, Id>,
    /// Something changed since the monitor last looked.
    pub changed: bool,
}

impl Crafting {
    fn new_request(&mut self, kind: Kind, item: Item, left: i64) -> Id {
        self.last = self.last.wrapping_add(1);
        let request = Request {
            kind,
            item,
            left,
            waits_for: Vec::new(),
            parent: None,
        };
        self.requests.insert(self.last, request);
        self.changed = true;
        self.last
    }

    fn list(&mut self, of: Option<Pos>) -> Id {
        if let Some(list) = self.lists.get(&of) {
            return *list;
        }
        let list = self.new_request(Kind::List, Item::plain(""), 0);
        self.lists.insert(of, list);
        list
    }

    fn wait_for(&mut self, who: Id, what: Id) {
        if let Some(what) = self.requests.get_mut(&what) {
            what.parent = Some(who);
        }
        if let Some(who) = self.requests.get_mut(&who) {
            who.waits_for.push(what);
        }
        self.changed = true;
    }

    /// Asks for items; `by`: the block that asks by itself. The monitor lists them.
    pub fn order(&mut self, stack: &Stack, by: Option<Pos>) {
        self.ask(Kind::Make, stack, by);
    }

    /// Asks for items to be handed on by the bus at `to`, crafted when there are none.
    pub fn hand(&mut self, stack: &Stack, to: Pos) {
        self.ask(Kind::Push { to, craft: true }, stack, Some(to));
    }

    fn ask(&mut self, kind: Kind, stack: &Stack, by: Option<Pos>) {
        let made = self.new_request(kind, stack.item.clone(), stack.count);
        self.queue.push_back(made);
        let list = self.list(None);
        self.wait_for(list, made);
        if by.is_some() {
            let list = self.list(by);
            self.wait_for(list, made);
        }
    }

    /// Whether the block already waits for this item.
    pub fn is_ordered(&self, item: &Item, by: Pos) -> bool {
        let list = self.lists.get(&Some(by));
        let list = list.and_then(|list| self.requests.get(list));
        let mut asked = list.into_iter().flat_map(|l| &l.waits_for);
        asked.any(|id| self.requests.get(id).is_some_and(|r| r.item == *item))
    }

    /// The block is gone, or on another network.
    pub fn forget(&mut self, by: Pos) {
        self.lists.remove(&Some(by));
    }

    pub fn is_idle(&self) -> bool {
        self.queue.is_empty()
    }

    fn one_done(&mut self, id: Id) {
        let Some(request) = self.requests.get(&id) else {
            return;
        };
        let (kind, parent) = (request.kind, request.parent);
        if let (Kind::Await | Kind::Missing, Some(parent)) = (kind, parent) {
            let waits = self.requests.get(&parent);
            if waits.is_some_and(|p| p.left > 0 && p.item == request.item) {
                self.one_done(parent);
            }
        }
        let Some(request) = self.requests.get_mut(&id) else {
            return;
        };
        request.left -= 1;
        self.changed = true;
        if request.left <= 0 {
            if let Some(parent) = request.parent.take() {
                self.drop_wait(parent, id);
            }
        }
    }

    fn drop_wait(&mut self, who: Id, what: Id) -> bool {
        let Some(who) = self.requests.get_mut(&who) else {
            return false;
        };
        let before = who.waits_for.len();
        who.waits_for.retain(|id| *id != what);
        who.waits_for.len() < before
    }

    /// Items came into the network.
    pub fn arrived(&mut self, stack: &Stack) {
        let mut count = stack.count;
        for id in self.waiting.clone() {
            let left = |all: &Self| all.requests.get(&id).map_or(0, |r| r.left);
            if self.requests.get(&id).is_some_and(|r| r.item == stack.item) {
                while count > 0 && left(self) > 0 {
                    self.one_done(id);
                    count -= 1;
                }
            }
        }
        self.sweep();
    }

    /// Works on every request once; the caller frees the processors first.
    pub fn tick(&mut self, net: &mut dyn Network) {
        if self.queue.is_empty() {
            return;
        }
        // What nobody could make may have a pattern now.
        for id in self.waiting.clone() {
            let known = self.requests.get(&id).is_some_and(|r| {
                r.kind == Kind::Missing && net.patterns().iter().any(|p| p.output.item == r.item)
            });
            while known && self.requests.get(&id).is_some_and(|r| r.left > 0) {
                self.one_done(id);
            }
        }
        for _ in 0..self.queue.len() {
            let Some(id) = self.queue.pop_front() else {
                break;
            };
            let Some(request) = self.requests.get(&id) else {
                continue;
            };
            if request.waits_for.is_empty() {
                if request.left <= 0 {
                    continue;
                }
                self.work_on(id, net);
            }
            if self.requests.get(&id).is_some_and(|r| r.left > 0) {
                self.queue.push_back(id);
            }
        }
        self.sweep();
    }

    fn work_on(&mut self, id: Id, net: &mut dyn Network) {
        let request = self.requests[&id].clone();
        if self.is_recursive(&request) {
            self.give_up(id);
            return;
        }
        if let Kind::Push { to, craft } = request.kind {
            self.push(id, to, craft, net);
            return;
        }
        let Some(number) = net
            .patterns()
            .iter()
            .position(|p| p.output.item == request.item)
        else {
            let missing = self.new_request(Kind::Missing, request.item, 1);
            self.waiting.push(missing);
            self.wait_for(id, missing);
            return;
        };
        let pattern = net.patterns()[number].clone();
        match pattern.place {
            Place::Interface(to) => self.hand_out(id, &pattern, to),
            Place::Chamber(chamber) => {
                for _ in 0..TRIES {
                    if self.requests.get(&id).is_none_or(|r| r.left <= 0) {
                        break;
                    }
                    if !net.start(chamber) {
                        break;
                    }
                    self.make(id, number, net);
                }
            }
        }
    }

    /// It is needed to make itself.
    fn is_recursive(&self, request: &Request) -> bool {
        let mut parent = request.parent;
        while let Some(above) = parent.and_then(|id| self.requests.get(&id)) {
            let pushes = matches!(above.kind, Kind::Push { .. });
            if !pushes && above.kind != Kind::List && above.item == request.item {
                return true;
            }
            parent = above.parent;
        }
        false
    }

    /// Ends the request and all that wait for it.
    fn give_up(&mut self, id: Id) {
        let Some(request) = self.requests.get_mut(&id) else {
            return;
        };
        request.left = 0;
        if let Some(parent) = request.parent.take() {
            self.give_up(parent);
            self.drop_wait(parent, id);
        }
        self.changed = true;
    }

    fn make(&mut self, id: Id, pattern: usize, net: &mut dyn Network) {
        let item = self.requests[&id].item.clone();
        let before = net.count(&item);
        match net.make(pattern) {
            Ok(()) => {
                for _ in before..net.count(&item) {
                    self.one_done(id);
                }
            }
            Err(lacking) if self.requests[&id].waits_for.is_empty() => {
                for stack in lacking {
                    let first = self.new_request(Kind::Make, stack.item, stack.count);
                    self.queue.push_back(first);
                    self.wait_for(id, first);
                }
            }
            Err(_) => {}
        }
    }

    /// Hands the ingredients of whole crafts to an interface and waits for what they give.
    fn hand_out(&mut self, id: Id, pattern: &Pattern, to: Pos) {
        let Some(request) = self.requests.get_mut(&id) else {
            return;
        };
        let each = pattern.output.count.max(1);
        let crafts = (request.left + each - 1) / each;
        request.left = crafts * each;
        let (item, all) = (request.item.clone(), request.left);
        let result = self.new_request(Kind::Await, item, all);
        self.waiting.push(result);
        self.wait_for(id, result);
        for need in pattern.needs() {
            let kind = Kind::Push { to, craft: true };
            let push = self.new_request(kind, need.item, need.count * crafts);
            self.queue.push_back(push);
            self.wait_for(id, push);
        }
    }

    fn push(&mut self, id: Id, to: Pos, craft: bool, net: &mut dyn Network) {
        for _ in 0..PUSHES {
            let request = &self.requests[&id];
            if request.left <= 0 {
                return;
            }
            let (item, wanted) = (request.item.clone(), request.left);
            if !net.can_push(to, &item.many(wanted)) {
                return;
            }
            let taken = net.take(&item, wanted);
            if taken == 0 {
                let kind = if craft { Kind::Make } else { Kind::Missing };
                let first = self.new_request(kind, item, 1);
                if craft {
                    self.queue.push_back(first);
                } else {
                    self.waiting.push(first);
                }
                self.wait_for(id, first);
                return;
            }
            let gone = if net.power(PUSH_POWER) {
                net.push(to, &item.many(taken))
            } else {
                0
            };
            for _ in 0..gone {
                self.one_done(id);
            }
            if gone < taken {
                net.put_back(&item, taken - gone);
                return;
            }
        }
    }

    /// The items the monitor lists.
    pub fn jobs(&self) -> Vec<Stack> {
        let mut jobs = Vec::new();
        for id in self.listed() {
            let request = &self.requests[&id];
            if request.left > 0 {
                add(&mut jobs, &request.item.many(1));
            }
        }
        jobs.sort_by(|a, b| a.item.cmp(&b.item));
        jobs
    }

    fn listed(&self) -> Vec<Id> {
        let list = self.lists.get(&None).and_then(|l| self.requests.get(l));
        let listed = list.map_or(Vec::new(), |l| l.waits_for.clone());
        let known = |id: &Id| self.requests.contains_key(id);
        listed.into_iter().filter(known).collect()
    }

    pub fn job(&self, item: &Item) -> Job {
        let mut job = Job::default();
        for id in self.listed() {
            let request = &self.requests[&id];
            if request.item == *item {
                job.left += request.left.max(0);
                self.describe(id, item, &mut job);
            }
        }
        job
    }

    fn describe(&self, id: Id, of: &Item, job: &mut Job) {
        let Some(request) = self.requests.get(&id) else {
            return;
        };
        if request.item != *of {
            match request.kind {
                Kind::Make => add(&mut job.steps, &request.item.many(1)),
                Kind::Missing => add(&mut job.missing, &request.item.many(1)),
                _ => {}
            }
        }
        for below in &request.waits_for {
            self.describe(*below, of, job);
        }
    }

    /// Ends the parts of the job `job` that make `part`.
    pub fn cancel(&mut self, job: &Item, part: &Item) {
        for id in self.listed() {
            if self.requests[&id].item == *job {
                self.cancel_part(id, part);
            }
        }
        self.sweep();
    }

    fn cancel_part(&mut self, id: Id, part: &Item) {
        let Some(request) = self.requests.get(&id) else {
            return;
        };
        if request.item == *part {
            self.end(id);
        } else {
            for below in request.waits_for.clone() {
                self.cancel_part(below, part);
            }
        }
    }

    fn end(&mut self, id: Id) {
        let below = self.requests.get(&id).map(|r| r.waits_for.clone());
        for below in below.unwrap_or_default() {
            self.end(below);
            self.drop_wait(id, below);
        }
        while self.requests.get(&id).is_some_and(|r| r.left > 0) {
            self.one_done(id);
        }
    }

    /// Everything that is waited for counts as done (the monitor's button).
    pub fn stop_waiting(&mut self) {
        for id in std::mem::take(&mut self.waiting) {
            while self.requests.get(&id).is_some_and(|r| r.left > 0) {
                self.one_done(id);
            }
        }
        self.sweep();
    }

    /// Forgets the requests that are done.
    fn sweep(&mut self) {
        let open = |id: &Id| self.requests.get(id).is_some_and(|r| r.left > 0);
        self.queue.retain(open);
        self.waiting.retain(open);
        let mut used: HashSet<Id> = self.lists.values().copied().collect();
        for id in self.queue.iter().chain(&self.waiting) {
            let mut next = Some(*id);
            while let Some(id) = next.filter(|id| used.insert(*id)) {
                next = self.requests.get(&id).and_then(|r| r.parent);
            }
        }
        self.requests.retain(|id, _| used.contains(id));
        let known: HashSet<Id> = self.requests.keys().copied().collect();
        for request in self.requests.values_mut() {
            request.waits_for.retain(|id| known.contains(id));
        }
    }
}
