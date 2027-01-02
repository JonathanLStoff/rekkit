---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o2-test-aura-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aura and flux: contract B

Write one contract file for each of aura_nodes, flux, with a scenario for every attribute in the outline at its level, numbers from the spec and the Java, never from the port. Work alone from these sources. Effects that need a rare roll are to be asked for by a test command or a prepared node, not waited for; note in the file what the port must offer for that. Done: the files parse and every attribute is named in a covers. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~130k tokens.
Covers: aura_nodes, flux
Read first: spec Aura node engine, Aura regeneration, Flux on nodes, Flux events
Java: AuraManager:259-333, AuraManager:616-737
Files: planning/mods/thaumrust_3.contract_b/aura_nodes.json, planning/mods/thaumrust_3.contract_b/flux.json

## Comments

### 2026-12-27T23:47:22Z · @test-smith

[test-smith] done: Contract B for aura_nodes (7 scenarios) and flux (7 scenarios): both parse and every outlined attribute is covered at its level. None of the scenarios has been played yet: no port code exists.
Files: planning/mods/thaumrust_3.contract_b/aura_nodes.json, planning/mods/thaumrust_3.contract_b/flux.json
STATUS: done. TESTS: 14 contract scenarios added, not run live; cargo test passes (1 existing test, none added). E2E: dry-run pass; it does not show that the contract_b steps work. COMMAND NEEDED: read a node's flux of one aspect. The scenarios use `node flux <x y z> <aspect> 0` and expect the reply's first number to be the amount held; the form is allowed, that reply is my assumption (written in both files' notes). COMMAND NEEDED: run one minor, moderate or major flux event of a named aspect at a node. Without it the event scenarios use fields of 24 or 36 nodes and waits of 2400 to 4800 ticks, against the ticket's wish not to wait for rolls; the estimated chance that one finds no event is about 1 in 100 or less. COMMAND NEEDED: read a node's base and type; shown by behaviour instead (where regeneration stops, the flux a dark node makes). UNTESTED: pure and unstable types across a reload (only dark and normal are); minor events of the other effect aspects (blindness, resistance, speed, jump, haste, fatigue, slowness, nausea), of Destruction, Insect, Void, Crop, Wood and Pure, and the wisp; Strength on event mobs; the moderate Weather event alone; that the storm thunders and not only rains (the detector shows a darker sky, the message names the event). UNSURE OF THE HARNESS: `execute if entity` replying 'Count: n', the `block` reply holding the detector's power, `execute positioned ... run fill`, and the magic mirror staying up by /setblock inside a niche of stone. INDEPENDENCE: I never opened the other writer's folder, but I ran `make contract-compare` once, before my files existed, filtered to error lines; it printed nothing. The JSON was written by target/fleet/gen_aura_b.py (scratch, not to be committed).

## Resolution

### 2026-12-27T23:47:22Z · @conductor

Contract B for aura_nodes (7 scenarios) and flux (7 scenarios): both parse and every outlined attribute is covered at its level. None of the scenarios has been played yet: no port code exists.
