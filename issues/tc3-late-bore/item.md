---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the arcane bore makes one cluster an ore too

# thaumrust_3: the arcane bore makes one cluster an ore too

hooks/src/glue/blocks/arcane_bore_dig.rs:228-288 (clustered) uses the count of raw metal, so Fortune and copper multiply the clusters. In 1.4.7 the ore's own drop was one block whatever the
Fortune (Utils#findSpecialMiningResult:792-817 copies that count), and the Pickaxe of the Core gives one cluster an ore since tc3-late-items (`core_pickaxe::mined`: share it).
Read the bore's own Java for it first (TileArcaneBore, where it calls findSpecialMiningResult) and correct the bore's scenarios that expect more.

Acceptance
- [ ] One ore block, one cluster, with a test.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/items/core_pickaxe.rs, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/arcane_bore.json

## Comments

### 2026-12-29T08:02:09Z · @hook-engineer

[hook-engineer] done: With the Pickaxe of the Core the arcane bore now gives at most one cluster per ore block, whatever the Fortune or the number of raw metal dropped.
Files: mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_dig.rs, planning/mods/thaumrust_3.contract/arcane_bore.json
STATUS: done
HOOKS: no new hook; the bore's own block entity tick -> arcane_bore_dig::hand_out: the cluster is found from the block and its tags before it goes, rolled once, and replaces all the block's drops through the shared core_pickaxe::mined.
JAVA: TileArcaneBore#dig:217-243 and Utils#findSpecialMiningResult:792-817. Items lying around the block are rolled there too, so an ore BLOCK lying as an item still becomes a cluster each. Lying raw metal no longer does (a decision: 1.4.7 had no raw metal, and one ore may have given many).
CONTRACT: no existing scenario expected more than one cluster an ore, so none was changed; added 'arcane bore gives one cluster an ore, whatever the fortune' (27 copper ores, wandfortune 10 so the chance is over 1: ==27 clusters, ==0 raw copper).
NOT DONE: the scenarios were not played in the game; the new one still has to be run by the harness.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T08:02:09Z · @conductor

With the Pickaxe of the Core the arcane bore now gives at most one cluster per ore block, whatever the Fortune or the number of raw metal dropped.
