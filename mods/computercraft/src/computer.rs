//! One computer (`Computer`, `LuaJLuaMachine` and the APIs): its screen, files, clock, redstone and the program that
//! runs on them. The game calls `tick` once a tick and answers what the program asks of the world (`World`).

use crate::files::{self, Files, Mode, Source};
use crate::lua::{s, Exit, Host, Res, Str, Table, Value, Vm, HOST};
use crate::rom;
use crate::terminal::Terminal;
use std::collections::VecDeque;
use std::path::PathBuf;

pub const SIDES: [&str; 6] = ["top", "bottom", "front", "back", "left", "right"];

const TICK: f64 = 0.05;
const MAX_EVENTS: usize = 4096;
/// Text the waiting events may hold.
const MAX_EVENT_BYTES: usize = 4 << 20;
/// Memory of one program.
const MAX_BYTES: usize = 16 << 20;
/// Ticks a program may run without yielding before it gets an error, and until it is switched off (5 s and 1.25 s).
const SOFT: u32 = 100;
const HARD: u32 = 125;

/// A value that goes between a program and the game.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Data {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(Str),
    List(Vec<Data>),
    Map(Vec<(String, Data)>),
}

impl From<&str> for Data {
    fn from(text: &str) -> Self {
        Self::Str(text.as_bytes().into())
    }
}

impl From<f64> for Data {
    fn from(n: f64) -> Self {
        Self::Num(n)
    }
}

impl From<bool> for Data {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}

impl Data {
    /// What the original gets of a Lua value: tables and functions are nothing.
    fn of(value: &Value) -> Self {
        match value {
            Value::Bool(b) => Self::Bool(*b),
            Value::Num(n) => Self::Num(*n),
            Value::Str(text) => Self::Str(text.clone()),
            _ => Self::Nil,
        }
    }

    fn lua(self, vm: &mut Vm) -> Value {
        match self {
            Self::Nil => Value::Nil,
            Self::Bool(b) => Value::Bool(b),
            Self::Num(n) => Value::Num(n),
            Self::Str(text) => Value::Str(text),
            Self::List(list) => {
                let list = list.into_iter().map(|d| d.lua(vm)).collect();
                vm.new_list(list)
            }
            Self::Map(entries) => {
                let mut table = Table::default();
                for (key, data) in entries {
                    let value = data.lua(vm);
                    table.set(s(&key), value);
                }
                vm.heap.table(table)
            }
        }
    }

    pub fn num(&self) -> Option<f64> {
        match self {
            Self::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<String> {
        match self {
            Self::Str(text) => Some(String::from_utf8_lossy(text).into_owned()),
            _ => None,
        }
    }

    /// As the original turns any value to text: `3` is "3.0", nil is empty.
    pub fn shown(&self) -> Vec<u8> {
        match self {
            Self::Bool(b) => b.to_string().into_bytes(),
            Self::Num(n) => java_number(*n).into_bytes(),
            Self::Str(text) => text.to_vec(),
            _ => Vec::new(),
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Self::Str(text) => text.len(),
            Self::List(list) => list.iter().map(Self::bytes).sum(),
            Self::Map(entries) => entries.iter().map(|(k, d)| k.len() + d.bytes()).sum(),
            _ => 0,
        }
    }
}

/// `Double.toString`.
pub fn java_number(n: f64) -> String {
    let size = n.abs();
    if n.is_nan() {
        "NaN".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if n == 0.0 || (1e-3..1e7).contains(&size) {
        format!("{n:?}")
    } else {
        let text = format!("{n:E}");
        match text.split_once('E') {
            Some((digits, power)) if !digits.contains('.') => format!("{digits}.0E{power}"),
            _ => text,
        }
    }
}

/// What a peripheral gives a program that calls it.
pub type Answer = Result<Vec<Data>, String>;

/// What the program can ask of the game around the computer.
pub trait World {
    fn methods(&mut self, side: usize) -> Vec<String>;
    fn call(
        &mut self,
        computer: &mut Computer,
        side: usize,
        method: &str,
        args: Vec<Data>,
    ) -> Answer;
    /// Read-only files the blocks around lend a computer that starts: path (`rom/...`) and contents.
    fn mounts(&mut self) -> Vec<(String, Vec<u8>)> {
        Vec::new()
    }
    /// A function of the `turtle` API (computers have none).
    fn turtle(&mut self, computer: &mut Computer, name: &str, args: Vec<Data>) -> Answer;
}

/// A disk that lies in a drive next to the computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    /// Tells one disk from another that takes its place.
    pub key: u64,
    /// None for a disk without files (a record).
    pub source: Option<Source>,
}

/// What stands at a side of the computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attached {
    pub kind: String,
    /// Tells one block from another that takes its place.
    pub key: u64,
    pub disk: Option<Disk>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Signal {
    pub power: u8,
    /// The colours of a bundled cable, one bit each.
    pub bundled: u16,
}

/// The program and what only lives while it runs.
struct Running {
    vm: Vm,
    filter: Option<Str>,
    paused: bool,
    /// Ticks the program has been going without a yield.
    ticks: u32,
    clock: f64,
    timers: Vec<(f64, f64)>,
    alarms: Vec<(f64, f64)>,
    /// Number of the next timer and the next alarm.
    tokens: (f64, f64),
    /// `os.time` at the last tick.
    hour: f64,
    events: VecDeque<(String, Vec<Data>)>,
    event_bytes: usize,
    files: Files,
    /// Where the disk of a side is mounted.
    mounted: [Option<String>; 6],
    seen: [Option<Attached>; 6],
}

/// What a program wants once it has stopped running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wish {
    Off,
    Reboot(u32),
}

pub struct Computer {
    pub id: u32,
    pub label: Option<String>,
    pub colour: bool,
    pub turtle: bool,
    pub term: Terminal,
    /// The folder of its files; None: they cannot be kept (no world).
    pub folder: Option<PathBuf>,
    pub limit: u64,
    /// World time in ticks.
    pub time: i64,
    /// How often it started.
    pub boots: u32,
    /// What stands around it, by side.
    pub around: [Option<Attached>; 6],
    pub outputs: [Signal; 6],
    inputs: [Signal; 6],
    input_changed: bool,
    running: Option<Box<Running>>,
    /// Events that came while the program was running (it has `running` then).
    during: Vec<(String, Vec<Data>)>,
    busy: bool,
    /// Ticks until it starts.
    starts: Option<u32>,
    wish: Option<Wish>,
    /// Ticks a reboot still waits: a program cannot reboot all the time.
    reboot: u32,
}

/// API and name of each function; its place here is its number.
const FUNCTIONS: &[(&str, &str)] = &[
    ("term", "write"),
    ("term", "scroll"),
    ("term", "setCursorPos"),
    ("term", "setCursorBlink"),
    ("term", "getCursorPos"),
    ("term", "getSize"),
    ("term", "clear"),
    ("term", "clearLine"),
    ("term", "setTextColour"),
    ("term", "setTextColor"),
    ("term", "setBackgroundColour"),
    ("term", "setBackgroundColor"),
    ("term", "isColour"),
    ("term", "isColor"),
    ("redstone", "getSides"),
    ("redstone", "setOutput"),
    ("redstone", "getOutput"),
    ("redstone", "getInput"),
    ("redstone", "setBundledOutput"),
    ("redstone", "getBundledOutput"),
    ("redstone", "getBundledInput"),
    ("redstone", "testBundledInput"),
    ("fs", "list"),
    ("fs", "combine"),
    ("fs", "getName"),
    ("fs", "getSize"),
    ("fs", "exists"),
    ("fs", "isDir"),
    ("fs", "isReadOnly"),
    ("fs", "makeDir"),
    ("fs", "move"),
    ("fs", "copy"),
    ("fs", "delete"),
    ("fs", "open"),
    ("fs", "getDrive"),
    ("fs", "getFreeSpace"),
    ("peripheral", "isPresent"),
    ("peripheral", "getType"),
    ("peripheral", "getMethods"),
    ("peripheral", "call"),
    ("os", "queueEvent"),
    ("os", "startTimer"),
    ("os", "setAlarm"),
    ("os", "shutdown"),
    ("os", "reboot"),
    ("os", "computerID"),
    ("os", "getComputerID"),
    ("os", "setComputerLabel"),
    ("os", "computerLabel"),
    ("os", "getComputerLabel"),
    ("os", "clock"),
    ("os", "time"),
    ("os", "day"),
    ("bit", "bnot"),
    ("bit", "band"),
    ("bit", "bor"),
    ("bit", "bxor"),
    ("bit", "brshift"),
    ("bit", "blshift"),
    ("bit", "blogic_rshift"),
];

/// Functions of the turtle API come from here on, by their place in `TURTLE`.
const TURTLE_IDS: u32 = HOST + 500;
/// Functions of file handles: a handle's number times 8, and the function's place in `HANDLE`.
const HANDLE_IDS: u32 = HOST + 1000;
const HANDLE: [&str; 8] = [
    "close",
    "flush",
    "readLine",
    "readAll",
    "readByte",
    "write",
    "writeLine",
    "writeByte",
];

/// `TurtleAPI`'s functions, in its order.
pub const TURTLE: &[&str] = &[
    "forward",
    "back",
    "up",
    "down",
    "turnLeft",
    "turnRight",
    "dig",
    "digUp",
    "digDown",
    "place",
    "placeUp",
    "placeDown",
    "drop",
    "select",
    "getItemCount",
    "getItemSpace",
    "detect",
    "detectUp",
    "detectDown",
    "compare",
    "compareUp",
    "compareDown",
    "attack",
    "attackUp",
    "attackDown",
    "dropUp",
    "dropDown",
    "suck",
    "suckUp",
    "suckDown",
    "getFuelLevel",
    "refuel",
    "compareTo",
    "transferTo",
];

impl Computer {
    pub fn new(id: u32, colour: bool, turtle: bool, width: i32, height: i32) -> Self {
        Self {
            id,
            label: None,
            colour,
            turtle,
            term: Terminal::new(width, height),
            folder: None,
            limit: 2 << 20,
            time: 0,
            boots: 0,
            around: Default::default(),
            outputs: Default::default(),
            inputs: Default::default(),
            input_changed: false,
            running: None,
            during: Vec::new(),
            busy: false,
            starts: None,
            wish: None,
            reboot: 60,
        }
    }

    pub fn is_on(&self) -> bool {
        self.running.is_some() || self.starts.is_some()
    }

    pub fn turn_on(&mut self) {
        if self.running.is_none() {
            self.starts = Some(self.starts.unwrap_or(0));
        }
    }

    pub fn turn_off(&mut self) {
        self.starts = None;
        self.stop();
    }

    pub fn restart(&mut self) {
        self.stop();
        self.starts = Some(0);
    }

    fn stop(&mut self) {
        if let Some(mut running) = self.running.take() {
            running.files.close_all();
            self.term.reset();
            self.outputs = Default::default();
        }
    }

    pub fn set_input(&mut self, side: usize, signal: Signal) {
        if self.inputs[side] != signal {
            self.inputs[side] = signal;
            self.input_changed = true;
        }
    }

    /// Tells the program something, when one runs.
    pub fn queue(&mut self, event: &str, args: Vec<Data>) {
        if let Some(running) = &mut self.running {
            running.queue(event, args);
        } else if self.busy && self.during.len() < MAX_EVENTS {
            self.during.push((event.into(), args));
        }
    }

    pub fn key(&mut self, code: i32) {
        self.queue("key", vec![f64::from(code).into()]);
    }

    pub fn typed(&mut self, c: char) {
        if (' '..='~').contains(&c) {
            self.queue("char", vec![c.to_string().as_str().into()]);
        }
    }

    /// A click (`button` 0 to 2) on a cell counted from 0.
    pub fn mouse(&mut self, event: &str, button: i32, x: i32, y: i32) {
        let args = [button, x + 1, y + 1];
        self.queue(event, args.map(|n| f64::from(n).into()).to_vec());
    }

    /// Where the disk of a side is mounted.
    pub fn mount_path(&self, side: usize) -> Option<&str> {
        self.running.as_ref()?.mounted[side].as_deref()
    }

    /// Goes on for one tick with at most `budget` instructions; how many were used.
    pub fn tick(&mut self, world: &mut dyn World, budget: i64) -> i64 {
        self.reboot = self.reboot.saturating_sub(1);
        match self.starts {
            Some(0) => {
                self.starts = None;
                self.start(world.mounts());
            }
            Some(n) => self.starts = Some(n - 1),
            None => {}
        }
        // The program borrows the computer while it runs.
        let Some(mut running) = self.running.take() else {
            return 0;
        };
        if std::mem::take(&mut self.input_changed) {
            running.queue("redstone", Vec::new());
        }
        running.time_passes(self.hours());
        running.look_around(&self.around);
        self.busy = true;
        let (alive, used) = running.go(self, world, budget);
        self.busy = false;
        for (event, args) in self.during.drain(..) {
            running.queue(&event, args);
        }
        self.running = Some(running);
        match self.wish.take() {
            Some(Wish::Off) => self.turn_off(),
            Some(Wish::Reboot(ticks)) => {
                self.stop();
                self.starts = Some(ticks);
            }
            None if !alive => self.stop(),
            None => {}
        }
        used
    }

    /// `os.time`: hours from 0 to 24, and `os.day`.
    fn hours(&self) -> f64 {
        (self.time + 6000).rem_euclid(24_000) as f64 / 1000.0
    }

    /// `lent`: files that join the ROM until the next start. The ROM's own win over them.
    fn start(&mut self, lent: Vec<(String, Vec<u8>)>) {
        self.boots = self.boots.wrapping_add(1);
        self.term.reset();
        self.input_changed = false;
        let mut files = Files::default();
        if let Some(folder) = &self.folder {
            files.mount("", "hdd", Source::Folder(folder.clone(), self.limit));
        } else {
            files.mount("", "hdd", Source::Fixed(Vec::new()));
        }
        let own = rom::FILES
            .iter()
            .map(|(path, data)| ((*path).into(), (*data).into()));
        let lent = lent.into_iter().filter_map(|(path, data)| {
            let path = files::clean(&path);
            Some((path.strip_prefix("rom/")?.to_string().into(), data.into()))
        });
        files.mount("rom", "rom", Source::Fixed(own.chain(lent).collect()));
        let mut vm = Vm::new(MAX_BYTES);
        let mut apis: Vec<(&str, Vec<(&str, u32)>)> = Vec::new();
        for (i, (api, name)) in FUNCTIONS.iter().enumerate() {
            match apis.iter_mut().find(|(a, _)| a == api) {
                Some((_, list)) => list.push((name, HOST + i as u32)),
                None => apis.push((api, vec![(name, HOST + i as u32)])),
            }
        }
        if self.turtle {
            let ids = TURTLE.iter().zip(TURTLE_IDS..).map(|(n, i)| (*n, i));
            apis.push(("turtle", ids.collect()));
        }
        for (api, list) in apis {
            let table = functions(&mut vm, list);
            if api == "redstone" {
                vm.set_global("rs", table.clone());
            }
            vm.set_global(api, table);
        }
        let Ok(bios) = vm.load(rom::BIOS, "bios") else {
            return;
        };
        vm.start(bios);
        self.running = Some(Box::new(Running {
            vm,
            filter: None,
            paused: false,
            ticks: 0,
            clock: 0.0,
            timers: Vec::new(),
            alarms: Vec::new(),
            tokens: (0.0, 0.0),
            hour: self.hours(),
            events: VecDeque::from([(String::new(), Vec::new())]),
            event_bytes: 0,
            files,
            mounted: Default::default(),
            seen: Default::default(),
        }));
    }
}

fn functions(vm: &mut Vm, list: Vec<(&str, u32)>) -> Value {
    let mut table = Table::default();
    for (name, id) in list {
        table.set(s(name), Value::Native(id));
    }
    vm.heap.table(table)
}

impl Running {
    fn queue(&mut self, event: &str, args: Vec<Data>) {
        let bytes: usize = args.iter().map(Data::bytes).sum();
        if self.events.len() < MAX_EVENTS && self.event_bytes + bytes <= MAX_EVENT_BYTES {
            self.event_bytes += bytes;
            self.events.push_back((event.into(), args));
        }
    }

    fn time_passes(&mut self, now: f64) {
        self.clock += TICK;
        let mut fired = Vec::new();
        self.timers.retain_mut(|(token, left)| {
            *left -= TICK;
            // The rest of adding up a twentieth many times is not a tick.
            let done = *left <= 1e-9;
            if done {
                fired.push(*token);
            }
            !done
        });
        for token in fired.drain(..) {
            self.queue("timer", vec![token.into()]);
        }
        // An alarm holds the hours it still waits.
        let passed = (now - self.hour).rem_euclid(24.0);
        self.hour = now;
        self.alarms.retain_mut(|(token, left)| {
            *left -= passed;
            let done = *left <= 1e-9;
            if done {
                fired.push(*token);
            }
            !done
        });
        for token in fired {
            self.queue("alarm", vec![token.into()]);
        }
    }

    /// Notices what was put next to the computer or taken away, and mounts the disks.
    fn look_around(&mut self, around: &[Option<Attached>; 6]) {
        for (side, now) in around.iter().enumerate() {
            let before = self.seen[side].clone();
            if before == *now {
                continue;
            }
            self.seen[side].clone_from(now);
            let name = SIDES[side];
            let key = |a: &Option<Attached>| a.as_ref().map(|a| (a.kind.clone(), a.key));
            let disk = |a: &Option<Attached>| a.as_ref().and_then(|a| a.disk.clone());
            let moved = key(&before) != key(now);
            if disk(&before).is_some() && (moved || disk(&before) != disk(now)) {
                if let Some(at) = self.mounted[side].take() {
                    self.files.unmount(&at);
                }
                self.queue("disk_eject", vec![name.into()]);
            }
            if moved && before.is_some() {
                self.queue("peripheral_detach", vec![name.into()]);
            }
            if moved && now.is_some() {
                self.queue("peripheral", vec![name.into()]);
            }
            if let Some(new) = disk(now).filter(|_| moved || disk(&before) != disk(now)) {
                self.mounted[side] = new
                    .source
                    .map(|source| self.files.mount_free("disk", name, source));
                self.queue("disk", vec![name.into()]);
            }
        }
    }

    /// Runs the program on the waiting events. Whether it still lives, and the instructions used.
    fn go(&mut self, computer: &mut Computer, world: &mut dyn World, budget: i64) -> (bool, i64) {
        let mut left = budget;
        while left > 0 && computer.wish.is_none() {
            for (event, args) in computer.during.drain(..) {
                self.queue(&event, args);
            }
            let mut vm = std::mem::replace(&mut self.vm, Vm::empty());
            let exit = if self.paused {
                if self.ticks == SOFT {
                    vm.interrupt("Too long without yielding");
                }
                let mut ask = Ask {
                    running: self,
                    computer,
                    world,
                };
                vm.run(&mut ask, left)
            } else {
                let Some((event, args)) = self.events.pop_front() else {
                    self.vm = vm;
                    break;
                };
                self.event_bytes -= args.iter().map(Data::bytes).sum::<usize>();
                let wanted = self.filter.as_ref();
                if wanted.is_some_and(|f| **f != *event.as_bytes()) && event != "terminate" {
                    self.vm = vm;
                    continue;
                }
                let mut values: Vec<Value> = args.into_iter().map(|d| d.lua(&mut vm)).collect();
                if !event.is_empty() {
                    values.insert(0, s(&event));
                }
                self.ticks = 0;
                let mut ask = Ask {
                    running: self,
                    computer,
                    world,
                };
                vm.resume(&mut ask, values, left)
            };
            left = vm.left().min(left - 1);
            self.vm = vm;
            self.paused = false;
            match exit {
                Exit::Yield(values) => self.filter = values.first().and_then(Value::to_bytes),
                Exit::Paused => {
                    self.paused = true;
                    self.ticks += 1;
                    return (self.ticks <= HARD, budget);
                }
                _ => return (false, budget - left.max(0)),
            }
        }
        (true, budget - left.max(0))
    }
}

/// A program's question to its computer or the world.
struct Ask<'a> {
    running: &'a mut Running,
    computer: &'a mut Computer,
    world: &'a mut dyn World,
}

type Said = Result<Vec<Data>, String>;

fn side(args: &[Data]) -> Result<usize, String> {
    let name = args.first().and_then(Data::text).ok_or("Expected string")?;
    let at = SIDES.iter().position(|side| *side == name);
    at.ok_or_else(|| "Invalid side.".into())
}

fn path(args: &[Data]) -> Result<String, String> {
    args.first()
        .and_then(Data::text)
        .ok_or_else(|| "Expected string".into())
}

fn paths(args: &[Data]) -> Result<(String, String), String> {
    match args {
        [Data::Str(_), Data::Str(_), ..] => Ok((path(args)?, args[1].text().unwrap_or_default())),
        _ => Err("Expected string, string".into()),
    }
}

/// `TermAPI#parseColour`: the bits of `colors` count from white, the screen's from black.
fn colour(args: &[Data], coloured: bool) -> Result<u8, String> {
    let n = args.first().and_then(Data::num).ok_or("Expected number")? as i32;
    if n <= 0 {
        return Err("Colour out of range".into());
    }
    let bits = 32 - n.leading_zeros();
    match 16u32.checked_sub(bits) {
        Some(index @ (0 | 15)) => Ok(index as u8),
        Some(index) if coloured => Ok(index as u8),
        Some(_) => Err("Colour not supported".into()),
        None => Err("Colour out of range".into()),
    }
}

fn int(args: &[Data], at: usize) -> Result<i32, String> {
    match args.get(at) {
        None | Some(Data::Nil) => Err("too few arguments".into()),
        Some(Data::Num(n)) if n.fract() != 0.0 || n.is_nan() => {
            Err("passed number is not an integer".into())
        }
        Some(Data::Num(n)) if *n >= 4_294_967_296.0 => {
            Err("number is too large (maximum allowed: 2^32-1)".into())
        }
        Some(Data::Num(n)) => Ok(*n as i64 as i32),
        Some(_) => Err("number expected".into()),
    }
}

impl Host for Ask<'_> {
    fn call(&mut self, vm: &mut Vm, id: u32, args: Vec<Value>) -> Res<Vec<Value>> {
        let args: Vec<Data> = args.iter().map(Data::of).collect();
        let said = if id >= HANDLE_IDS {
            let id = id - HANDLE_IDS;
            self.handle(id / 8, HANDLE[(id % 8) as usize], &args)
        } else if id >= TURTLE_IDS {
            let name = TURTLE.get((id - TURTLE_IDS) as usize).unwrap_or(&"");
            self.world.turtle(self.computer, name, args)
        } else {
            match FUNCTIONS.get((id - HOST) as usize) {
                Some(("fs", "open")) => return self.open(vm, &args),
                Some(("term", name)) => self.term(name, &args),
                Some(("redstone", name)) => self.redstone(name, &args),
                Some(("fs", name)) => {
                    vm.charge(2000);
                    self.fs(name, &args)
                }
                Some(("peripheral", name)) => {
                    vm.charge(100);
                    self.peripheral(name, args)
                }
                Some(("os", name)) => self.os(name, args),
                Some((_, name)) => bit(name, &args),
                None => Ok(Vec::new()),
            }
        };
        match said {
            Ok(list) => Ok(list.into_iter().map(|d| d.lua(vm)).collect()),
            Err(message) => vm.error(message),
        }
    }
}

impl Ask<'_> {
    fn term(&mut self, name: &str, args: &[Data]) -> Said {
        let coloured = self.computer.colour;
        let term = &mut self.computer.term;
        match term_call(term, coloured, name, args) {
            Some(said) => said,
            None => Ok(Vec::new()),
        }
    }

    fn redstone(&mut self, name: &str, args: &[Data]) -> Said {
        if name == "getSides" {
            let sides = SIDES.iter().map(|side| (*side).into()).collect();
            return Ok(vec![Data::List(sides)]);
        }
        match (name, args) {
            ("setOutput", [Data::Str(_), Data::Bool(on)]) => {
                self.computer.outputs[side(args)?].power = if *on { 15 } else { 0 };
                return Ok(Vec::new());
            }
            ("setOutput", _) => return Err("Expected string, boolean".into()),
            ("setBundledOutput", [Data::Str(_), Data::Num(n)]) => {
                self.computer.outputs[side(args)?].bundled = *n as i64 as u16;
                return Ok(Vec::new());
            }
            ("testBundledInput", [Data::Str(_), Data::Num(n)]) => {
                let mask = *n as i64;
                let input = i64::from(self.computer.inputs[side(args)?].bundled);
                return Ok(vec![(input & mask == mask).into()]);
            }
            ("setBundledOutput" | "testBundledInput", _) => {
                return Err("Expected string, number".into())
            }
            _ => {}
        }
        let side = side(args)?;
        Ok(vec![match name {
            "getOutput" => (self.computer.outputs[side].power > 0).into(),
            "getInput" => (self.computer.inputs[side].power > 0).into(),
            "getBundledOutput" => f64::from(self.computer.outputs[side].bundled).into(),
            _ => f64::from(self.computer.inputs[side].bundled).into(),
        }])
    }

    fn fs(&mut self, name: &str, args: &[Data]) -> Said {
        let files = &mut self.running.files;
        if let "combine" | "move" | "copy" = name {
            let (a, b) = paths(args)?;
            match name {
                "combine" => return Ok(vec![files::combine(&a, &b).as_str().into()]),
                "move" => files.rename(&a, &b)?,
                _ => files.copy(&a, &b)?,
            }
            return Ok(Vec::new());
        }
        let path = path(args)?;
        Ok(vec![match name {
            "list" => {
                let names = files.list(&path)?;
                Data::List(names.iter().map(|n| n.as_str().into()).collect())
            }
            "getName" => files::name(&path).as_str().into(),
            "getSize" => (files.size(&path)? as f64).into(),
            "exists" => files.exists(&path).into(),
            "isDir" => files.is_dir(&path).into(),
            "isReadOnly" => files.read_only(&path).into(),
            "getDrive" => files.drive(&path)?.map_or(Data::Nil, |d| d.as_str().into()),
            "getFreeSpace" => (files.free_space(&path)? as f64).into(),
            "makeDir" => {
                files.make_dir(&path)?;
                return Ok(Vec::new());
            }
            _ => {
                files.delete(&path)?;
                return Ok(Vec::new());
            }
        }])
    }

    /// `fs.open`: a table with the functions of the mode, or nil.
    fn open(&mut self, vm: &mut Vm, args: &[Data]) -> Res<Vec<Value>> {
        vm.charge(2000);
        let (path, mode) = match paths(args) {
            Ok(both) => both,
            Err(message) => return vm.error(message),
        };
        let (kind, names): (Mode, &[(&str, &str)]) = match mode.as_str() {
            "r" => (
                Mode::Read,
                &[("readLine", "readLine"), ("readAll", "readAll")],
            ),
            "rb" => (Mode::Read, &[("read", "readByte")]),
            "w" | "a" | "wb" | "ab" => {
                let kind = if mode.starts_with('w') {
                    Mode::Write
                } else {
                    Mode::Append
                };
                let text: &[_] = &[
                    ("write", "write"),
                    ("writeLine", "writeLine"),
                    ("flush", "flush"),
                ];
                let binary: &[_] = &[("write", "writeByte"), ("flush", "flush")];
                (kind, if mode.ends_with('b') { binary } else { text })
            }
            _ => return vm.error("Unsupported mode"),
        };
        let Ok(id) = self.running.files.open(&path, kind) else {
            return Ok(vec![Value::Nil]);
        };
        let number = |what: &str| {
            let what = HANDLE.iter().position(|n| *n == what).unwrap_or(0) as u32;
            HANDLE_IDS + id * 8 + what
        };
        let mut list = vec![("close", number("close"))];
        list.extend(names.iter().map(|(name, what)| (*name, number(what))));
        Ok(vec![functions(vm, list)])
    }

    fn handle(&mut self, id: u32, name: &str, args: &[Data]) -> Said {
        let files = &mut self.running.files;
        let first = args.first().cloned().unwrap_or_default();
        match name {
            "close" => files.close(id),
            "flush" => files.flush(id),
            "readLine" => {
                let line = files.read_line(id);
                return Ok(vec![line.map_or(Data::Nil, |l| Data::Str(l.into()))]);
            }
            "readAll" => return Ok(vec![Data::Str(files.read_all(id).into())]),
            "readByte" => {
                let byte = files.read_byte(id);
                return Ok(vec![byte.map_or(Data::Nil, |b| f64::from(b).into())]);
            }
            "writeByte" => {
                if let Some(n) = first.num() {
                    files.write(id, &[n as i64 as u8])?;
                }
            }
            "write" => files.write(id, &first.shown())?,
            _ => {
                let mut line = first.shown();
                line.push(b'\n');
                files.write(id, &line)?;
            }
        }
        Ok(Vec::new())
    }

    fn peripheral(&mut self, name: &str, mut args: Vec<Data>) -> Said {
        let side = side(&args)?;
        let kind = self.computer.around[side].as_ref().map(|a| a.kind.clone());
        match name {
            "isPresent" => Ok(vec![kind.is_some().into()]),
            "getType" => Ok(vec![kind.map_or(Data::Nil, |k| k.as_str().into())]),
            "getMethods" => Ok(vec![match kind {
                Some(_) => {
                    let methods = self.world.methods(side);
                    Data::List(methods.iter().map(|m| m.as_str().into()).collect())
                }
                None => Data::Nil,
            }]),
            _ => {
                let Some(method) = args.get(1).and_then(Data::text) else {
                    return Err("Expected string, string".into());
                };
                if kind.is_none() {
                    return Err("No peripheral attached".into());
                }
                if !self.world.methods(side).contains(&method) {
                    return Err(format!("No such method {method}"));
                }
                match method.as_str() {
                    "hasData" if kind.as_deref() == Some("drive") => {
                        return Ok(vec![self.running.mounted[side].is_some().into()])
                    }
                    "getMountPath" if kind.as_deref() == Some("drive") => {
                        let at = self.running.mounted[side].as_deref();
                        return Ok(vec![at.map_or(Data::Nil, Data::from)]);
                    }
                    _ => {}
                }
                args.drain(..2);
                self.world.call(self.computer, side, &method, args)
            }
        }
    }

    fn os(&mut self, name: &str, mut args: Vec<Data>) -> Said {
        let running = &mut *self.running;
        let computer = &mut *self.computer;
        Ok(vec![match name {
            "queueEvent" => {
                let event = path(&args)?;
                args.remove(0);
                running.queue(&event, args);
                return Ok(Vec::new());
            }
            "startTimer" => {
                let [Data::Num(seconds)] = args[..] else {
                    return Err("Expected number".into());
                };
                let token = running.tokens.0;
                running.tokens.0 += 1.0;
                if running.timers.len() < MAX_EVENTS {
                    running.timers.push((token, seconds));
                }
                token.into()
            }
            "setAlarm" => {
                let [Data::Num(time)] = args[..] else {
                    return Err("Expected number".into());
                };
                if !(0.0..=24.0).contains(&time) {
                    return Err("Number out of range".into());
                }
                let token = running.tokens.1;
                running.tokens.1 += 1.0;
                let wait = (time - running.hour).rem_euclid(24.0);
                if running.alarms.len() < MAX_EVENTS {
                    running.alarms.push((token, wait));
                }
                token.into()
            }
            "shutdown" => {
                computer.wish = Some(Wish::Off);
                return Ok(Vec::new());
            }
            "reboot" => {
                computer.wish = Some(Wish::Reboot(computer.reboot));
                computer.reboot = 60;
                return Ok(Vec::new());
            }
            "computerID" | "getComputerID" => f64::from(computer.id).into(),
            "setComputerLabel" => {
                computer.label = match args.first() {
                    None | Some(Data::Nil) => None,
                    Some(Data::Str(text)) => Some(String::from_utf8_lossy(text).into_owned()),
                    Some(_) => return Err("Expected string or nil".into()),
                };
                return Ok(Vec::new());
            }
            "computerLabel" | "getComputerLabel" => {
                computer.label.as_deref().map_or(Data::Nil, Data::from)
            }
            "clock" => running.clock.into(),
            "time" => computer.hours().into(),
            _ => (((computer.time + 6000).div_euclid(24_000) + 1) as f64).into(),
        }])
    }
}

/// The screen functions computers and monitors share. None: no such function.
pub fn term_call(term: &mut Terminal, coloured: bool, name: &str, args: &[Data]) -> Option<Said> {
    let number = |at: usize| args.get(at).and_then(Data::num);
    let none = Some(Ok(Vec::new()));
    match name {
        "write" => {
            let text = args.first().map(Data::shown).unwrap_or_default();
            term.write(&text);
            term.x = term.x.saturating_add(text.len() as i32);
        }
        "scroll" => match number(0) {
            Some(rows) => term.scroll(rows as i32),
            None => return Some(Err("Expected number".into())),
        },
        "setCursorPos" => match (number(0), number(1)) {
            (Some(x), Some(y)) => {
                (term.x, term.y) = ((x as i32).saturating_sub(1), (y as i32).saturating_sub(1));
            }
            _ => return Some(Err("Expected number, number".into())),
        },
        "setCursorBlink" => match args.first() {
            Some(Data::Bool(on)) => term.blink = *on,
            _ => return Some(Err("Expected boolean".into())),
        },
        "getCursorPos" => {
            let at = [term.x, term.y].map(|n| (f64::from(n) + 1.0).into());
            return Some(Ok(at.to_vec()));
        }
        "getSize" => {
            let size = [term.width, term.height].map(|n| f64::from(n).into());
            return Some(Ok(size.to_vec()));
        }
        "clear" => term.clear(),
        "clearLine" => term.clear_line(),
        "setTextColour" | "setTextColor" => match colour(args, coloured) {
            Ok(colour) => term.text = colour,
            Err(message) => return Some(Err(message)),
        },
        "setBackgroundColour" | "setBackgroundColor" => match colour(args, coloured) {
            Ok(colour) => term.back = colour,
            Err(message) => return Some(Err(message)),
        },
        "isColour" | "isColor" => return Some(Ok(vec![coloured.into()])),
        _ => return None,
    }
    none
}

fn bit(name: &str, args: &[Data]) -> Said {
    let a = int(args, 0)?;
    let result = match name {
        "bnot" => !a,
        "band" => a & int(args, 1)?,
        "bor" => a | int(args, 1)?,
        "bxor" => a ^ int(args, 1)?,
        "brshift" => a.wrapping_shr(int(args, 1)? as u32),
        "blshift" => a.wrapping_shl(int(args, 1)? as u32),
        _ => (a as u32).wrapping_shr(int(args, 1)? as u32) as i32,
    };
    Ok(vec![f64::from(result as u32).into()])
}
