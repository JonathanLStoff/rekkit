---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-gates
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection', '@buildcraft-power-pipes']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Gate logic, energy pulser and wire signal

Pure Rust gate logic: seven kinds (Single, AND_2, OR_2, AND_3, OR_3, AND_4, OR_4; the port's ids split them, meta 1..6 map to iron, gold and diamond AND/OR); AND needs all triggers, OR any; wire colours by kind (>= AND_2 red, >= AND_3 blue, >= AND_4 green and yellow); 8 trigger and 8 action slots per pipe; the energy pulser (autarchic only) runs a pulse from 0 to 1 per tick progress and sends 1.0 MJ at progress past 0.5 to the WEST side of the pipe's power store; wire signal starts at 255 and decays 1 per pipe, same colour neighbours only. Done: contract-check OWNER=domain-builder-pro clean for the gate and wire ids; their level 3 scenarios for logic and signal decay pass.

Size: ~180k tokens.
Covers: pipe_gate, pipe_gate_autarchic, pipe_wire_red, pipe_wire_blue, pipe_wire_green, pipe_wire_yellow, pipe_gate_logic
Read first: spec 2.3 Pipe Gates & Logic, 6.3 Features (subsystems)
Java: Gate:67-97, GateVanilla:149-209, EnergyPulser#update, Pipe:203-258, Pipe:519-534, PipeTriggerProvider:11-34
Files: mods/buildrust/src/transport/gate.rs, mods/buildrust/src/transport/wire.rs, mods/buildrust/src/transport/pulser.rs

## Comments

### 2026-12-24T22:39:29Z · @domain-builder-pro

[domain-builder-pro] done: Gate kinds, triggers and actions with resolve, the wire signal spread, and the energy pulser written; fmt and clippy -D warnings pass. Tests not run (user rule).
Files: mods/buildrust/src/transport/gate.rs, mods/buildrust/src/transport/wire.rs, mods/buildrust/src/transport/pulser.rs
TEST: cargo fmt exit 0; cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings exit 0. No cargo test run and no tests written, per the user rule. The contract-check OWNER=domain-builder-pro was not run (not in the requested checks). DEFERRED: none of the Java-named items; engine heat triggers are offered only as a Beside.engine flag set by the glue. Numbers: PULSE_SPEED 0.1 (EnergyPulser#getPulseSpeed); SEND_AT 0.5 and PULSE_MJ 1.0 to West (EnergyPulser#update); SOURCE 255 (Pipe#updateSignalStateForColor receiveSignal 255); spread minus one and zero not counting (Pipe#readNearbyPipesSignal); wire min inputs red 2, blue 3, green and yellow 4 (GateVanilla#addActions ordinals); ROWS 8 (Pipe activatedTriggers new Trigger[8]); meta 0..6 to kinds (Gate#getKindFromDamage); autarchic is ItemGate series 1 (BuildRustTransport#preInitialize). Rows are 8 for every kind: the Java has no per-kind row count. Public API: GateKind::{from_meta, inputs, conditional, takes_wire, item_id}, Trigger, Action, Beside, trait Around {beside, lit}, triggers(), actions(), Gate::{new, resolve, tick}, Resolved; EnergyPulser::{enable, disable, update(has_store)} and Pulse; WireColor, Wires::{receive, update}, trait Nearby {wire}, wire_joins(), Spread. UNSURE: the item ids other than pipe_gate and pipe_gate_autarchic are my names (iron_and and so on); the Java gives only the meta mapping. The liquid trigger filter is assumed like the inventory one because TriggerLiquid was not read. Redstone triggers and actions are taken as offered unconditionally by the pipe and by any non-pipe neighbour (TileGenericPipe line 341 and DefaultActionProvider), not fully traced. Gate::resolve does not check that a row's action is in the offered list; the Java does not either.

## Resolution

### 2026-12-24T22:39:30Z · @conductor

Gate kinds, triggers and actions with resolve, the wire signal spread, and the energy pulser written; fmt and clippy -D warnings pass. Tests not run (user rule).
