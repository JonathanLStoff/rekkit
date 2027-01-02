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

# thaumrust_3: raw iron, gold and copper have the aspects of their ore

# thaumrust_3: raw iron, gold and copper have the aspects of their ore

In 1.4.7 mining an ore gave the ore itself, which has aspects (Config:1913, 1930, 2864). Today it drops raw metal, which has none here, so what a player mines cannot be melted or studied. The conductor's
decision: a raw metal has exactly the aspects its ore block has, raw iron, raw gold and raw copper, and any other metal the mod gives aspects to by the ore's tag (tin, silver, lead) through that metal's
raw material tag (`c:raw_materials/<metal>`) if the data format takes tags; else say so. The block of raw metal is new to the game: leave it without.
Look at how the ore blocks' entries are written in mods/thaumrust_3/content/data/thaumrust_3/item_aspects (and objects_mods.rs for the tags). Add a scenario: one raw iron melts in a crucible into the same as one iron ore.

Acceptance
- [ ] The three raw metals have their ore's aspects, with a unit or manifest test.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/content/data/thaumrust_3/item_aspects, mods/thaumrust_3/src/aspects, planning/mods/thaumrust_3.contract/aspects.json

## Comments

### 2026-12-29T08:05:18Z · @hook-engineer

[hook-engineer] done: Raw iron, gold and copper (and raw tin, silver and uranium by tag) have exactly their ore's aspects; raw metal blocks have none. The new crucible scenario is written but has not been played in the game.
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_plain.json, mods/thaumrust_3/src/aspects/objects_mods.rs, planning/mods/thaumrust_3.contract/aspects.json
STATUS: done. HOOKS: none new or changed, only table entries. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test aspects:: 83 passed. Raw iron and gold share their ore's item entry. The format takes tags, so c:raw_materials/{copper,tin,silver,uranium} share the ore tag's entry; horizon's convention_tags.rs has c:raw_materials/copper. Raw lead has none: the original has no entry for lead ore (the existing test says so). The blocks of raw iron, gold and copper have an empty entry, because their recipe of nine raw metals would otherwise now give them aspects. Tests added: raw_metal_has_the_aspects_of_its_ore, a_block_of_raw_metal_has_none. Scenario added to aspects.json: 'one raw iron melts into the same as one iron ore; raw gold and raw copper into their ores' aspects'. NOT played in the harness: the conductor should include it in the next scenario run.

## Resolution

### 2026-12-29T08:05:18Z · @conductor

Raw iron, gold and copper (and raw tin, silver and uranium by tag) have exactly their ore's aspects; raw metal blocks have none. The new crucible scenario is written but has not been played in the gam
