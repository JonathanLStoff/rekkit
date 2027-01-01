---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-b-g3
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contracts B: decay block, flowing and still myst lava, volcano controller (independent check)

Write contract files for these four blocks independently from the Java and the spec, in the same fields as the other contract ticket. GUI: 8 tile slots, 4 notebook tabs and 4 page slots at the same positions, plus the ink tank gauge (16 x 70 px, filled to ink/1000). Do not read the other contract. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: unstable, lavaflow, lavastill, volcanocontroller
Read first: spec Machines / devices, Hazards
Java: BlockDecay#b, BlockMystLavaMoving#b, BlockVolcanoController#b
Files: planning/mods/mystcraft.contract_b/unstable.json, planning/mods/mystcraft.contract_b/lavaflow.json, planning/mods/mystcraft.contract_b/lavastill.json, planning/mods/mystcraft.contract_b/volcanocontroller.json

## Comments

### 2026-12-31T10:47:51Z · @test-smith

[test-smith] partial: Four B block contracts written from BlockDecay, BlockMystLavaMoving, BlockMystLavaStill, BlockVolcanoController. Lava flow and still lava have one scenario each (vanilla lava pictures). Unstable and volcano controller have no scenario and volcano faces are null (base face index unresolved, OPEN). make contract-check is not clean: contract_check.py crashes on an expect_item string in a file of the folder, so it is unproven.
Files: planning/mods/mystcraft.contract_b/unstable.json, planning/mods/mystcraft.contract_b/lavaflow.json, planning/mods/mystcraft.contract_b/lavastill.json, planning/mods/mystcraft.contract_b/volcanocontroller.json
Outline vs Java differences: unstable hardness is 0.9375 in the ctor, overridden per handler (outline says handler only); lavaflow, lavastill and volcano light 255, volcano hardness 1.0, decay tick rate 100 all agree. Unstable faces: handler 0 uses blocks.png cell 32 (other metas 33,35,36,38). Unstable drops nothing (f_ returns null), pick gives the decay item. Lava shape 'fluid' is my value. GUI 8 slots and ink gauge in the brief do not apply: none of these four has a GUI in its Java. Unobservable with current steps and left without scenarios: unstable hardness, handler effects, light 255, lava basalt 1 in 200, volcano pipe. Lava breakage drop is open: no step checks it.

### 2026-12-31T20:41:25Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:41:25Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
