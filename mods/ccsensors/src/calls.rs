//! The controller's 11 computer methods: their arguments, answers and failure texts.
//!
//! A failure is a value like any other, never an error: the Lua programs test for its words.

use crate::sensor::{Aim, Aims, Sensor};

pub const PERIPHERAL_KIND: &str = "SensorController";

/// The methods in the original's order.
pub const METHODS: [&str; 11] = [
    "getConnectedComputers",
    "getAllReadings",
    "getSensorReading",
    "getSensorNames",
    "getSensorInfo",
    "getAvailableTargets",
    "setTarget",
    "setSensorRange",
    "getAvailableReadings",
    "setReading",
    "getSensorReading2",
];

const MISSING: &str = "Missing arguments";
const MISSING_SENSOR: &str = "Missing arguments:Sensor";
/// Without the `s`, for `getSensorInfo` only.
const MISSING_INFO_SENSOR: &str = "Missing argument:Sensor";
const NOT_FOUND: &str = "Sensor Not Found.";
const NO_CARD: &str = "no card in slot";
const DISABLED: &str = "Card is disabled.";
const NO_TARGETS: &str = "No Sensor Selected or no targets found";
const NO_READINGS: &str = "No Readings found";
const NO_SUCH_READING: &str = "no such reading.";

/// A Lua value. No method takes or gives a table.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Num(f64),
    Text(String),
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i32> for Value {
    fn from(number: i32) -> Self {
        Self::Num(f64::from(number))
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Num(number)
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Self::Bool(flag)
    }
}

impl Value {
    /// The value as text, a whole number without decimals; `None` for nil.
    fn text(&self) -> Option<String> {
        match self {
            Self::Nil => None,
            Self::Bool(flag) => Some(flag.to_string()),
            Self::Num(number) => Some(number.to_string()),
            Self::Text(text) => Some(text.clone()),
        }
    }

    /// The whole number it holds, as a number or as text.
    fn whole(&self) -> Option<i32> {
        let number = match self {
            Self::Num(number) => *number,
            Self::Text(text) => text.trim().parse().ok()?,
            Self::Nil | Self::Bool(_) => return None,
        };
        let fits =
            number.fract() == 0.0 && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number);
        fits.then_some(number as i32)
    }
}

/// A loaded sensor on the controller's channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The dimension's id, `minecraft:overworld`.
    pub dimension: String,
    pub place: [i32; 3],
    pub sensor: Sensor,
}

/// The sensor modules, 1 to 11: what they are called and how they look around.
pub trait Modules {
    /// Whether the module's mod is here.
    fn enabled(&self, module: u8) -> bool;
    /// `World SensorModule`.
    fn full_name(&self, module: u8) -> &'static str;
    /// `World`.
    fn short_name(&self, module: u8) -> &'static str;
    fn probes(&self, module: u8) -> &'static [&'static str];
    /// The block ids a probe looks for, joined by commas. `probe` is one the module has.
    fn target_ids(&self, module: u8, probe: usize) -> String;
    /// The fields a probe reads, joined by commas. `probe` is one the module has.
    fn fields(&self, module: u8, probe: usize) -> String;
    /// The targets of a probe, which need not be the chosen one, as `name,x,y,z`.
    fn targets(&mut self, member: &Member, probe: usize, range: i32) -> Vec<String>;
    /// The reading of the member's chosen probe: name, value, name, value; or one failure text.
    /// `fields` are the names the program asked for, empty for the probe's own list.
    fn read(&mut self, member: &Member, aim: &Aim, fields: &[String]) -> Vec<Value>;
}

/// Splits `name,x,y,z`, from the right, so the name may hold commas. `None` when it is no target.
pub fn parse_target(text: &str) -> Option<(&str, [i32; 3])> {
    let mut parts = text.rsplitn(4, ',');
    let z = parts.next()?.parse().ok()?;
    let y = parts.next()?.parse().ok()?;
    let x = parts.next()?.parse().ok()?;
    Some((parts.next()?, [x, y, z]))
}

/// Answers a call of `method` on the controller at `place`, with `computers` attached.
///
/// `members` are the loaded sensors on its channel now, in the network's order. Of two with one
/// name the first is meant and the other hidden. A call can change their probes, which are saved, and `aims`.
pub fn call(
    method: &str,
    args: &[Value],
    place: [i32; 3],
    computers: usize,
    members: &mut [Member],
    aims: &mut Aims,
    modules: &mut impl Modules,
) -> Vec<Value> {
    let too_few = match (method, args.len()) {
        ("getSensorReading" | "getAvailableTargets", 0) | ("getSensorReading2", 0..=2) => {
            Some(MISSING_SENSOR)
        }
        ("getSensorInfo", 0) => Some(MISSING_INFO_SENSOR),
        ("getAvailableReadings", 0) | ("setTarget" | "setSensorRange" | "setReading", 0..=1) => {
            Some(MISSING)
        }
        _ => None,
    };
    if let Some(words) = too_few {
        return vec![words.into()];
    }

    match method {
        "getConnectedComputers" => return vec![Value::Num(computers as f64)],
        "getAllReadings" => {
            let mut readings = Vec::new();
            for at in 0..members.len() {
                let (before, rest) = members.split_at_mut(at);
                let member = &mut rest[0];
                let hidden = before
                    .iter()
                    .any(|other| other.sensor.name() == member.sensor.name());
                if !hidden {
                    readings.extend(read(member, aims, modules, &[]));
                }
            }
            return readings;
        }
        "getSensorNames" => return names(members),
        _ => {}
    }

    let member = args.first().and_then(Value::text).and_then(|name| {
        members
            .iter_mut()
            .find(|member| member.sensor.name() == name)
    });
    match (method, member) {
        ("getSensorReading", Some(member)) => read(member, aims, modules, &args[1..]),
        ("getSensorInfo", Some(member)) => info(member, place, aims, modules, &args[1..]),
        ("getSensorReading2", Some(member)) => {
            read_probe(member, aims, modules, &args[1], &args[2], &args[3..])
        }
        ("getSensorReading" | "getSensorInfo" | "getSensorReading2", None) => {
            vec![NOT_FOUND.into()]
        }

        ("getAvailableTargets", Some(member)) => targets(member, aims, modules, args.get(1)),
        ("getAvailableTargets", None) => vec![NO_TARGETS.into()],

        ("setTarget", member) => {
            let aim = member.and_then(|member| member.sensor.aim(aims));
            vec![aim.is_some_and(|aim| set_target(aim, &args[1])).into()]
        }

        ("setSensorRange", Some(member)) => vec![match member.sensor.aim(aims) {
            Some(aim) => {
                // The original fails on what is no whole number; here the range stays.
                aim.range = args[1].whole().unwrap_or(aim.range);
                aim.range.into()
            }
            None => NO_CARD.into(),
        }],
        ("setSensorRange", None) => vec![0.into()],

        ("getAvailableReadings", member) => {
            match member.and_then(|member| module(&member.sensor)) {
                Some(module) => modules
                    .probes(module)
                    .iter()
                    .map(|&name| name.into())
                    .collect(),
                None => vec![NO_READINGS.into()],
            }
        }

        ("setReading", member) => {
            vec![member
                .is_some_and(|member| choose_probe(member, modules, &args[1]))
                .into()]
        }

        _ => vec![format!("no such Method:{method}").into()],
    }
}

/// The number of the module card in the slot.
fn module(sensor: &Sensor) -> Option<u8> {
    u8::try_from(sensor.module())
        .ok()
        .filter(|&module| module > 0)
}

/// Each name once.
fn names(members: &[Member]) -> Vec<Value> {
    let mut names: Vec<Value> = Vec::new();
    for member in members {
        let name = member.sensor.name().into();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The module of a card that can read, or the words that say why not.
fn working(sensor: &Sensor, modules: &impl Modules) -> Result<u8, &'static str> {
    match module(sensor) {
        None => Err(NO_CARD),
        Some(module) if !modules.enabled(module) => Err(DISABLED),
        Some(module) => Ok(module),
    }
}

fn read(
    member: &mut Member,
    aims: &mut Aims,
    modules: &mut impl Modules,
    fields: &[Value],
) -> Vec<Value> {
    if let Err(words) = working(&member.sensor, modules) {
        return vec![words.into()];
    }
    let Some(aim) = member.sensor.aim(aims).cloned() else {
        return vec![NO_CARD.into()];
    };
    let fields: Vec<String> = fields.iter().filter_map(Value::text).collect();
    modules.read(member, &aim, &fields)
}

/// `getSensorReading2`: the probe and the target stay chosen.
fn read_probe(
    member: &mut Member,
    aims: &mut Aims,
    modules: &mut impl Modules,
    probe: &Value,
    target: &Value,
    fields: &[Value],
) -> Vec<Value> {
    if let Err(words) = working(&member.sensor, modules) {
        return vec![words.into()];
    }
    if !choose_probe(member, modules, probe) {
        let probe = probe.text().unwrap_or_else(|| "nil".to_owned());
        return vec![format!("Probe '{probe}' not found in Module.").into()];
    }
    if *target != Value::Nil {
        if let Some(aim) = member.sensor.aim(aims) {
            set_target(aim, target);
        }
    }
    read(member, aims, modules, fields)
}

fn choose_probe(member: &mut Member, modules: &impl Modules, probe: &Value) -> bool {
    let probes = module(&member.sensor).map_or(&[][..], |module| modules.probes(module));
    match probe {
        Value::Num(_) => probe
            .whole()
            .and_then(|index| usize::try_from(index).ok())
            .is_some_and(|index| member.sensor.choose_probe(index, probes.len())),
        _ => probe
            .text()
            .is_some_and(|name| member.sensor.choose_probe_named(&name, probes)),
    }
}

/// Always true, as in the original; text that is no target clears the choice.
fn set_target(aim: &mut Aim, target: &Value) -> bool {
    aim.target = target.text().filter(|text| parse_target(text).is_some());
    true
}

fn targets(
    member: &mut Member,
    aims: &mut Aims,
    modules: &mut impl Modules,
    probe: Option<&Value>,
) -> Vec<Value> {
    let (Ok(module), Some(probe)) = (working(&member.sensor, modules), probe) else {
        return Vec::new();
    };
    let probes = modules.probes(module);
    let index = match probe {
        Value::Nil => return Vec::new(),
        Value::Num(_) => probe.whole().and_then(|index| usize::try_from(index).ok()),
        // An unknown name means the first probe.
        _ => probe.text().map(|name| {
            probes
                .iter()
                .position(|probe| probe.eq_ignore_ascii_case(&name))
                .unwrap_or(0)
        }),
    };
    let Some(index) = index.filter(|&index| index < probes.len()) else {
        return vec![NO_TARGETS.into()];
    };
    let Some(range) = member.sensor.aim(aims).map(|aim| aim.range) else {
        return Vec::new();
    };
    modules
        .targets(member, index, range)
        .into_iter()
        .map(Value::Text)
        .collect()
}

/// The pairs `getSensorInfo` gives when no key is asked for.
const INFO_KEYS: [&str; 10] = [
    "cardType",
    "Name",
    "ShortName",
    "ActiveReading",
    "ActiveReadingID",
    "Distance",
    "SensorRange",
    "xCoord",
    "yCoord",
    "zCoord",
];

fn info(
    member: &mut Member,
    controller: [i32; 3],
    aims: &mut Aims,
    modules: &impl Modules,
    keys: &[Value],
) -> Vec<Value> {
    if keys.is_empty() {
        let [x, y, z] = member.place;
        return INFO_KEYS
            .iter()
            .flat_map(|&key| {
                let value = match key {
                    // Only here: asked for by name, the original does not know these three.
                    "xCoord" => x.into(),
                    "yCoord" => y.into(),
                    "zCoord" => z.into(),
                    _ => info_value(member, controller, aims, modules, key),
                };
                [key.into(), value]
            })
            .collect();
    }

    let mut pairs = Vec::new();
    let mut keys = keys.iter();
    while let Some(key) = keys.next() {
        let name = key.text().unwrap_or_default().to_ascii_lowercase();
        pairs.push(key.clone());
        pairs.push(match name.as_str() {
            "targetsbyprobe" | "fieldsbyprobe" => {
                // The probe's number is used up, not echoed.
                let number = keys.next().and_then(Value::whole);
                by_probe(&member.sensor, modules, number, name == "targetsbyprobe")
            }
            _ => info_value(member, controller, aims, modules, &name),
        });
    }
    pairs
}

fn by_probe(sensor: &Sensor, modules: &impl Modules, number: Option<i32>, targets: bool) -> Value {
    let Some(module) = module(sensor) else {
        return NO_CARD.into();
    };
    match number.and_then(|number| usize::try_from(number).ok()) {
        Some(probe) if probe < modules.probes(module).len() => if targets {
            modules.target_ids(module, probe)
        } else {
            modules.fields(module, probe)
        }
        .into(),
        _ => "".into(),
    }
}

fn info_value(
    member: &mut Member,
    controller: [i32; 3],
    aims: &mut Aims,
    modules: &impl Modules,
    key: &str,
) -> Value {
    let [x, y, z] = member.place;
    let sensor = &mut member.sensor;
    let module = module(sensor);
    match key.to_ascii_lowercase().as_str() {
        "cardtype" => match module {
            Some(module) => modules.full_name(module),
            // A new sensor, as against one whose card was taken out.
            None if sensor.module() == 0 => "Blank Sensor Card",
            None => "No Sensor Card",
        }
        .into(),
        "shortname" => module
            .map_or("No Sensor Card", |module| modules.short_name(module))
            .into(),
        "name" => sensor.name().into(),
        "activereading" => module
            .map_or("No Sensor", |module| {
                usize::try_from(sensor.probe())
                    .ok()
                    .and_then(|probe| modules.probes(module).get(probe).copied())
                    .unwrap_or("undefined")
            })
            .into(),
        "activereadingid" => sensor.probe().into(),
        "distance" => squared_distance(member.place, controller).into(),
        "loc" => format!("{x},{y},{z}").into(),
        "probes" => module.map_or(NO_CARD.into(), |module| {
            modules.probes(module).join(",").into()
        }),
        "sensorrange" => sensor
            .aim(aims)
            .map_or(NO_CARD.into(), |aim| aim.range.into()),
        _ => NO_SUCH_READING.into(),
    }
}

/// From the middle of the sensor to the corner of the controller, squared, as in the original.
fn squared_distance(sensor: [i32; 3], controller: [i32; 3]) -> f64 {
    sensor
        .iter()
        .zip(controller)
        .map(|(&from, to)| (f64::from(from) + 0.5 - f64::from(to)).powi(2))
        .sum()
}
