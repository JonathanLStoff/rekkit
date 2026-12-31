---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-calls
- mod:ccsensors
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@ccsensors-sensor-controller', '@ccsensors-scaffold-mod', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Controller methods: arguments, answers and failure texts

Pure Rust: the 11 methods as one function from (method, arguments, the sensors on the channel) to a list of values. The sensors come through a small trait (name, state, place, module names, probes, range, targets, fields, read), which the reading engine and the module cards of the `other` part fill in; until then a sensor without a module answers `no card in slot`. Exact texts, pair order and key words of 2.3.2; failures are values, never errors. Fix the listed bugs: whole numbers accepted for the range and the ByProbe keys, names of any type, no crash without a module card. The first argument (the sensor's name) is passed on to the module with the rest, as in the original: what the module makes of it is settled by the `other` part. Its own value type stays small and maps one to one on rekkit_hooks::peripheral::Value. Done: the crate builds and clippy is clean.

Size: ~140k tokens.
Covers: controller_peripheral
Read first: spec 2.3 Controller and its computer peripheral
Java: TileEntitySensorController#callMethod, TileEntitySensorController#getSensorInfo, TileEntityComputerSensor#getReading2, TileEntityComputerSensor#a
Files: mods/ccsensors/src/calls.rs, mods/ccsensors/src/lib.rs

## Comments

### 2026-12-30T00:27:59Z · @domain-builder-pro

[domain-builder-pro] done: The controller's 11 methods as one pure function, calls::call, with the Modules trait for the reading engine to fill in; clippy clean, untested.
Files: mods/ccsensors/src/calls.rs, mods/ccsensors/src/lib.rs
PUBLIC API (mods/ccsensors/src/calls.rs):
PERIPHERAL_KIND: &str; METHODS: [&str; 11] in the original's order.
enum Value { Nil, Bool(bool), Num(f64), Text(String) }, From<&str|String|i32|f64|bool>.
struct Member { place: [i32; 3], sensor: Sensor }.
trait Modules { enabled(&self, u8)->bool; full_name(&self, u8)->&'static str; short_name(&self, u8)->&'static str; probes(&self, u8)->&'static [&'static str]; target_ids(&self, u8, probe: usize)->String; fields(&self, u8, probe: usize)->String; targets(&mut self, &Member, probe: usize, range: i32)->Vec<String>; read(&mut self, &Member, &Aim, fields: &[String])->Vec<Value> }.
parse_target(&str)->Option<(&str, [i32; 3])>.
call(method: &str, args: &[Value], place: [i32; 3], computers: usize, members: &mut [Member], aims: &mut Aims, modules: &mut impl Modules)->Vec<Value>.
HOOKS: in Peripheral::call, collect the loaded sensors on the controller's channel afresh (network order) as Members, call(), then store and save each member whose sensor changed (setReading and getSensorReading2 change the probe). Map peripheral Str bytes with from_utf8_lossy and List/Map arguments to Nil. Put the result in Reply::values, never Reply::error. One server-wide Aims. Modules::read and targets are only called for a card in the slot whose mod is enabled; the implementer clamps the range, looks up aim.target again with parse_target, and gives 'No Available Targets.', 'no results' and 'Invalid Reading Id' itself. Until modules exist an implementation with no probes is enough.
NOT HERE: counting attached computers (attach, detach after a few silent ticks) is left to the hooks: keep caller id -> last tick and pass the count.
DEVIATIONS: (1) the ticket and spec 2.3.2 say the module gets all arguments, sensor name first; spec 2.4.2's Port column says fields start after the name, and at the 4th argument for getSensorReading2. Followed 2.4.2: read() gets only the field names. (2) A numeric probe is taken as its index in getAvailableTargets, setReading and getSensorReading2 (2.4.2). (3) Choices the spec leaves open: setSensorRange without a card answers 'no card in slot'; an unreadable range leaves it and answers the present one; a ByProbe key with no or a bad number gives an empty text; an out-of-range probe number in getAvailableTargets gives 'No Sensor Selected or no targets found'; nil arguments never crash (nil fields are left out).
CHECKS: cargo clippy --all-targets -D warnings clean; make contract-check clean. No unit tests written and cargo test not run (owner's rule): behaviour is untested.
DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-30T00:27:59Z · @conductor

The controller's 11 methods as one pure function, calls::call, with the Modules trait for the reading engine to fill in; clippy clean, untested.
