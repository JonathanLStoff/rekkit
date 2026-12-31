---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-a-wd
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contract A: writing desk

Write the writing desk contract from the Java: two-half placement, GUI 0 slots, drop rules from the head only, hardness 2.5. GUI: 8 tile slots, 4 notebook tabs (filtered, x 37, y 14 + i*37) and 4 page slots at (241, 60), (241, 8), (385, 8), (385, 60); ink tank frame 16 x 70 px at window (132, 7), filled to ink/1000 of the inner height. Scenarios per attribute at their levels. Do not read the port. Done: make contract-check is clean for writing_desk.

Size: ~30k tokens.
Covers: writing_desk
Read first: spec Machines / devices, Complete registry, Hazards
Java: BlockWritingDesk#a
Files: planning/mods/mystcraft.contract/writing_desk.json

## Comments

### 2026-12-31T10:46:53Z · @test-smith

[test-smith] partial: Contract files written for writing_desk; make contract-check MOD=mystcraft does not finish, because other workers' files (falling_block, linkbook_entity, unstable) use a string expect_item that scripts/contract_check.py line 488 cannot concatenate. Mine use the list form it expects.
Files: planning/mods/mystcraft.contract/writing_desk.json
Scenario step kinds used: setblock, place, use, give, hold, command, wait, expect_block, expect_container, expect_item, expect_message, expect_data, reload_chunk, key, tp, look, ctl. expect_container, expect_data and has_book=/rotation= block states are not confirmed against the harness; the lectern/bookstand/receptacle state names are invented here. Hardness and tool are not written (schema has no field); the feature 'hardness' attributes are open. Receptacle shape is a plate [0,0,0,16,6,16]; linkportal and starfissure use an empty outline [0,0,0,0,0,0] for no collision. Crystal faces use the asset-map crystal.png for all faces.

### 2026-12-31T10:46:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:47:48Z · @test-smith

[test-smith] partial: Writing desk contract written (two-block placement, head-only drops, GUI slots, ink gauge, hardness not in schema). make contract-check MOD=mystcraft does not finish because of other workers' string expect_item in falling_block, linkbook_entity and unstable contracts.
Files: planning/mods/mystcraft.contract/writing_desk.json
The ink gauge is modelled as a fluid gauge 16x70 at (132,7), full 1000. Unverified step kinds: expect_container and has_book=/part= block states. Foot-half drop is checked by breaking the head only.

### 2026-12-31T10:47:48Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:48:24Z · @test-smith

[test-smith] partial: Writing desk contract written (two-block placement, head-only drops, GUI slots, ink gauge, hardness not in schema). make contract-check MOD=mystcraft does not finish because of other workers' string expect_item in falling_block, linkbook_entity and unstable contracts.
Files: planning/mods/mystcraft.contract/writing_desk.json
The ink gauge is modelled as a fluid gauge 16x70 at (132,7), full 1000. Unverified step kinds: expect_container and has_book=/part= block states. Foot-half drop is checked by breaking the head only.

### 2026-12-31T10:48:24Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:53:30Z · @test-smith

[test-smith] partial: Writing desk contract written (two-block placement, head-only drops, GUI slots, ink gauge, hardness not in schema). make contract-check MOD=mystcraft does not finish because of other workers' string expect_item in falling_block, linkbook_entity and unstable contracts.
Files: planning/mods/mystcraft.contract/writing_desk.json
The ink gauge is modelled as a fluid gauge 16x70 at (132,7), full 1000. Unverified step kinds: expect_container and has_book=/part= block states. Foot-half drop is checked by breaking the head only.

### 2026-12-31T10:53:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
