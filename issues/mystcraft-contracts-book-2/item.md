---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-a-g2
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contracts A: book receptacle, crystal, link portal, star fissure

Write contract files for the receptacle, crystal, link portal and star fissure from the Java: attachment rules, pulse and book behaviour, portal frame tension, travel. Scenarios for each attribute, with expectations from the original's numbers. Do not read the port. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: receptacle, crystal, linkportal, starfissure
Read first: spec Machines / devices, Hooks needed
Java: BlockBookReceptacle#b_, BlockCrystal#a, BlockLinkPortal#a, BlockStarFissure#a
Files: planning/mods/mystcraft.contract/receptacle.json, planning/mods/mystcraft.contract/crystal.json, planning/mods/mystcraft.contract/linkportal.json, planning/mods/mystcraft.contract/starfissure.json

## Comments

### 2026-12-31T10:46:57Z · @test-smith

[test-smith] partial: Contract files written for receptacle, crystal, linkportal, starfissure; make contract-check MOD=mystcraft does not finish, because other workers' files (falling_block, linkbook_entity, unstable) use a string expect_item that scripts/contract_check.py line 488 cannot concatenate. Mine use the list form it expects.
Files: planning/mods/mystcraft.contract/receptacle.json, planning/mods/mystcraft.contract/crystal.json, planning/mods/mystcraft.contract/linkportal.json, planning/mods/mystcraft.contract/starfissure.json
Scenario step kinds used: setblock, place, use, give, hold, command, wait, expect_block, expect_container, expect_item, expect_message, expect_data, reload_chunk, key, tp, look, ctl. expect_container, expect_data and has_book=/rotation= block states are not confirmed against the harness; the lectern/bookstand/receptacle state names are invented here. Hardness and tool are not written (schema has no field); the feature 'hardness' attributes are open. Receptacle shape is a plate [0,0,0,16,6,16]; linkportal and starfissure use an empty outline [0,0,0,0,0,0] for no collision. Crystal faces use the asset-map crystal.png for all faces.

### 2026-12-31T10:47:54Z · @test-smith

[test-smith] partial: Contract files written for receptacle, crystal, linkportal, starfissure. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle.
Files: planning/mods/mystcraft.contract/receptacle.json, planning/mods/mystcraft.contract/crystal.json, planning/mods/mystcraft.contract/linkportal.json, planning/mods/mystcraft.contract/starfissure.json
Receptacle shape is the plate [0,0,0,16,6,16]. Linkportal and starfissure use an empty outline for no collision. Unverified step kinds: expect_data, expect_message, and has_book= block state. The receptacle redstone pulse check is only a message match, not a proven pulse.

### 2026-12-31T10:47:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:48:28Z · @test-smith

[test-smith] partial: Contract files written for receptacle, crystal, linkportal, starfissure. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle.
Files: planning/mods/mystcraft.contract/receptacle.json, planning/mods/mystcraft.contract/crystal.json, planning/mods/mystcraft.contract/linkportal.json, planning/mods/mystcraft.contract/starfissure.json
Receptacle shape is the plate [0,0,0,16,6,16]. Linkportal and starfissure use an empty outline for no collision. Unverified step kinds: expect_data, expect_message, and has_book= block state. The receptacle redstone pulse check is only a message match, not a proven pulse.

### 2026-12-31T10:48:28Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T10:53:35Z · @test-smith

[test-smith] partial: Contract files written for receptacle, crystal, linkportal, starfissure. make contract-check MOD=mystcraft does not finish: other workers' falling_block, linkbook_entity and unstable contracts use a string expect_item that scripts/contract_check.py line 488 cannot handle.
Files: planning/mods/mystcraft.contract/receptacle.json, planning/mods/mystcraft.contract/crystal.json, planning/mods/mystcraft.contract/linkportal.json, planning/mods/mystcraft.contract/starfissure.json
Receptacle shape is the plate [0,0,0,16,6,16]. Linkportal and starfissure use an empty outline for no collision. Unverified step kinds: expect_data, expect_message, and has_book= block state. The receptacle redstone pulse check is only a message match, not a proven pulse.

### 2026-12-31T10:53:35Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
