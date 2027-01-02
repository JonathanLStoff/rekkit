---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-a-g1
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contracts A: book binder, link modifier, lectern, book stand

Write one contract file per block from the Java in the spec's Machines section: shape, facing, faces, gui (slots and gauges), energy null, and the attributes in the features file for these blocks. GUI facts: book binder has a filtered blank-page input at (241, 27), a result at (385, 27) that consumes inputs when taken; link modifier has one filtered book slot at (80, 35); lectern and bookstand show one book with no gauge. Scenarios per attribute at their levels, with expectations from the original's behaviour. Do not read the port. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: bookbinder, linkmodder, lectern, bookstand
Read first: spec Machines / devices, Complete registry, Hazards
Java: BlockBookBinder#a, BlockLinkModifier#a, BlockLectern#a, BlockBookstand#a
Files: planning/mods/mystcraft.contract/bookbinder.json, planning/mods/mystcraft.contract/linkmodder.json, planning/mods/mystcraft.contract/lectern.json, planning/mods/mystcraft.contract/bookstand.json

## Comments

### 2026-12-31T10:47:00Z · @test-smith

[test-smith] partial: Contract files written for bookbinder, linkmodder, lectern, bookstand; make contract-check MOD=mystcraft does not finish, because other workers' files (falling_block, linkbook_entity, unstable) use a string expect_item that scripts/contract_check.py line 488 cannot concatenate. Mine use the list form it expects.
Files: planning/mods/mystcraft.contract/bookbinder.json, planning/mods/mystcraft.contract/linkmodder.json, planning/mods/mystcraft.contract/lectern.json, planning/mods/mystcraft.contract/bookstand.json
Scenario step kinds used: setblock, place, use, give, hold, command, wait, expect_block, expect_container, expect_item, expect_message, expect_data, reload_chunk, key, tp, look, ctl. expect_container, expect_data and has_book=/rotation= block states are not confirmed against the harness; the lectern/bookstand/receptacle state names are invented here. Hardness and tool are not written (schema has no field); the feature 'hardness' attributes are open. Receptacle shape is a plate [0,0,0,16,6,16]; linkportal and starfissure use an empty outline [0,0,0,0,0,0] for no collision. Crystal faces use the asset-map crystal.png for all faces.

### 2026-12-31T10:47:00Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:47:58Z · @test-smith

[test-smith] partial: Contract files written for bookbinder, linkmodder, lectern, bookstand. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle. These files use the list form it expects.
Files: planning/mods/mystcraft.contract/bookbinder.json, planning/mods/mystcraft.contract/linkmodder.json, planning/mods/mystcraft.contract/lectern.json, planning/mods/mystcraft.contract/bookstand.json
Unverified step kinds: expect_container, expect_data, and has_book= / rotation= block states. Hardness has no schema field and is not written. Lectern and bookstand state names are invented here.

### 2026-12-31T10:47:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:48:31Z · @test-smith

[test-smith] partial: Contract files written for bookbinder, linkmodder, lectern, bookstand. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle. These files use the list form it expects.
Files: planning/mods/mystcraft.contract/bookbinder.json, planning/mods/mystcraft.contract/linkmodder.json, planning/mods/mystcraft.contract/lectern.json, planning/mods/mystcraft.contract/bookstand.json
Unverified step kinds: expect_container, expect_data, and has_book= / rotation= block states. Hardness has no schema field and is not written. Lectern and bookstand state names are invented here.

### 2026-12-31T10:48:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:53:38Z · @test-smith

[test-smith] partial: Contract files written for bookbinder, linkmodder, lectern, bookstand. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle. These files use the list form it expects.
Files: planning/mods/mystcraft.contract/bookbinder.json, planning/mods/mystcraft.contract/linkmodder.json, planning/mods/mystcraft.contract/lectern.json, planning/mods/mystcraft.contract/bookstand.json
Unverified step kinds: expect_container, expect_data, and has_book= / rotation= block states. Hardness has no schema field and is not written. Lectern and bookstand state names are invented here.

### 2026-12-31T10:53:38Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
