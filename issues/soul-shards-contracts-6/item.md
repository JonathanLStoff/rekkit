---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-crystal-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): soul crystal

Write planning/mods/oxidized_shards.contract_b/soul_crystal.json: shape (the box of setBlockBounds, 0.2 to 0.8 wide and 0.2 to 2 high), facing none, faces (crystal.png, drawn by code), gui null, energy null, and a scenario for every attribute of soul_crystal in the outline, those of the blocks part too. Done: the file is valid, each outlined attribute covered.

Size: ~60k tokens.
Covers: soul_crystal
Read first: spec 3.3 Soul crystal, Soul crystal block entity, Soul crystal look, Block properties
Java: BlockSoulTower:4-32, ModelSoulTower:6-25
Files: planning/mods/oxidized_shards.contract_b/soul_crystal.json

## Comments

### 2026-12-28T16:12:37Z · @test-smith

[test-smith] done: Contract B for soul_crystal written: shape, facing, faces, gui, energy, light and 5 scenarios covering all 3 outlined attributes. Not played: the mod's crate does not exist yet.
Files: planning/mods/oxidized_shards.contract_b/soul_crystal.json
STATUS: done
TESTS: 5 scenarios added, none run (no port to play them on). The JSON parses; no tool validated the steps.
E2E: dry-run fail, expected at this step: 'no mod oxidized_shards under mods/'. cargo test fails for the same reason (no mods/oxidized_shards/Cargo.toml). make contract-check reads the merged contract, not contract_b, so it says nothing about this file.
UNTESTED: the look (three turning, pulsing layers) and the forge's glyphs, the harness cannot measure them; hardness 5, only indirectly by mining. The spec says glyphs are not an attribute.

Sources: bounds BlockSoulTower:7-12; light a(1.0F) and hardness c(5.0F) SoulShards:108; texture '/crystal.png' at the archive root, TESRSoulTower:20.
The piston scenario covers no outlined attribute; it is from the spec's Block properties (block entities are not pushed).
To check at the first live run: the light scenario uses `horizon-ctl light` (one lowercase hex digit per block, read in Horizon's agent/mod.rs of the main checkout; this worktree's horizon/ gave no search results). The by-hand scenario gives haste 5 so mining takes about 12 s instead of 25 s, below break's 30 s limit; haste does not change drops.

Independence: I did not open or search oxidized_shards.contract content for the crystal. I ran one count-only Grep in that folder with a glob that matched no file. make contract-check, which I ran, reads that folder and printed the missing-attribute lines of four other items (corrupted_essence, corrupted_fragment, corrupted_ingot, vile_dust); nothing about the crystal's content.
make e2e-gen rewrote mods/oxidized_shards/tests/e2e_actions.json (it was there before; 'nothing new' added). I did not review its drafts.
Spec section 3.3 says only the unregistered infuser refers to the crystal; BlockSoulForge:118 does too, as the section 'Soul forge glyphs' says.

## Resolution

### 2026-12-28T16:12:37Z · @conductor

Contract B for soul_crystal written: shape, facing, faces, gui, energy, light and 5 scenarios covering all 3 outlined attributes. Not played: the mod's crate does not exist yet.
