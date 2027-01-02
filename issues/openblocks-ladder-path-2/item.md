---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-ladder-path-scaffolding-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ladder / path / scaffolding: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: ladder, path, scaffolding
Read first: spec ladder, path, scaffolding
Files: planning/mods/openblocks.contract_b/ladder.json, planning/mods/openblocks.contract_b/path.json, planning/mods/openblocks.contract_b/scaffolding.json

## Comments

### 2026-12-30T00:38:23Z · @test-smith

[test-smith] partial: Contract files for ladder, path and scaffolding written from the Java (BlockLadder, BlockPath, BlockPathRenderer, BlockScaffolding, Config 638-646); make contract-check passes. Several attributes have no scenario (no harness read for opacity or sound, no way to set the despawn rate or trigger a scheduled tick, no face-culling read).
Files: planning/mods/openblocks.contract_b/ladder.json, planning/mods/openblocks.contract_b/path.json, planning/mods/openblocks.contract_b/scaffolding.json
TESTS: 13 scenarios in 3 files (ladder 5, path 4, scaffolding 4); E2E: not run (test-writer mode, no code yet, per the brief). make contract-check MOD=openblocks OWNER=test-smith: passes. Java facts used: ladder shape closed bottom [0,0,0,16,2,16], open panel 2/16 on facing side (facing bits 0 +z, 1 -z, 2 +x, 3 -x), bit 4 open = isLadder, bit 8 top, hardness 3.0, normal render (func_149645_b 0); path shape [0,0,0,16,1.6,16] (0.1 tall), collision null, placed only on UP side-solid, drops and removes on neighbour update; path sub-boxes: width/length nextDouble*0.3+0.1, x/z nextDouble*(1-size), top 0.05*nextDouble+0.02, 10 tries seeded (x^31)*(y^11)*z ^ i*113 (Java precedence: ^ is below *, so the seed is ((x^31)*(y^11)*z) ^ (i*113)), overlap skipped; scaffolding full cube, hardness 0.1, random tick removes with chance 1/4 (Config.scaffoldingDespawnRate default 4 from spec, rate 0 breaks at once), fuel burn 100 (Config 644). Faces: no getIcon in any of the three, so one sprite per block: assets/openblocks/textures/blocks/{ladder,path,scaffolding}.png#0 (archive path form not confirmed by the schema, contract-check passes without comparing). Fields hardness and drawing are extra keys, not in the --schema listing; the check did not reject them. UNTESTED (blockers): ladder 'open panel on the facing side (4 facings), closed plate at top or bottom' (no step measures a non-default outline); ladder 'wood sound, not opaque, normal render' (no host read; partial hardness only via destroy speed); path 'not opaque'; path 'drawing: ... baked as model variants picked by position' (only the live photo of a field; variant pick is contract-check's job); scaffolding 'not opaque' and 'hardness' (hardness via destroy speed ctl, opacity not read); scaffolding 'random tick ... (0 breaks at once)' and 'tick (random or scheduled)': the rate-0 half and the scheduled half need a config setter and a scheduled-tick trigger; scaffolding 'face not drawn against another scaffolding': no read of face culling. The ctl verbs creative_tabs, block_state_destroy_speed and item_burn_time are taken from make hook-find names; the builder should confirm them when the harness runs. Path default hardness is not given: the spec says OpenBlock default 1.0, but openmods' OpenBlock does not set it in the lines read, so it was left out. Spec and Java agree on every number checked; the spec's path plan (16 variants, pick by hash of x,y,z) is a port choice, not a Java fact. Process note: I ran a directory listing of planning/mods/ (the other writer's folder name appeared in that output; I did not open it) and one attempt to read another mod's contract folder was denied by the permission classifier; I did not retry it.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
