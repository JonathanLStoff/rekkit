---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:imaginary-serious-eraser-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: serious glasses and epic eraser: contract (writer B)

Write one contract file per name from the Java (ItemImaginationGlasses BASTARD, ItemEpicEraser): helmet slot, stack size 1, max damage 15, glint, creative entries, and a scenario per attribute in planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~50k tokens.
Covers: serious_glasses, epic_eraser
Read first: spec serious_glasses, epic_eraser
Files: planning/mods/openblocks.contract_b/serious_glasses.json, planning/mods/openblocks.contract_b/epic_eraser.json

## Comments

### 2026-12-30T01:52:16Z · @test-smith

[test-smith] done: Writer B contract files for serious_glasses (8 scenarios) and epic_eraser (8 scenarios) written from the Java; py -3 target/fleet/check_b.py reports only content-author notes (missing in the port) for each name.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/serious_glasses.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/epic_eraser.json
TESTS: contract scenarios only (no Rust). Serious: L1 (armour, photo, durability level 2), L3 visibility (pencil, crayon, inverted crayon, and a no-glasses solid_only contrast), L4 no-recipe (the pencil glasses' ingredients give no serious glasses) and a /give check. Epic: L1 (stack size, max damage 15, glint, via ctl inventory), level 2 craft wear, L3 three scenarios (damage 13 gives 14, damage 14 gives none, each at the level-3 threshold), L4 recipe (lapis, slimeball, white wool; red wool refused), lore removal (copy keeps keep:1 and has no Lore; two erasers refused). UNTESTED / partial: serious glasses 'no loot' and 'no config gate' are not proved: a loot table has no absence test in a finite number of openings, and the config gate is not a step; the L4 text says 'no recipe' and only the pencil and paper inputs are tested, not every recipe. The creative tab is not read by any step (the give checks the item exists). Epic 'glint' and 'max damage' are read from ctl inventory with the component names max_stack_size, max_damage and enchantment_glint_override: the reply format of inventory is not in the brief, so a fresh agent should confirm the regex when the harness runs. The lore recipe's negative 'no Lore' uses a regex with a lookahead, which the harness regex (Python style, as the brief's own examples use) accepts. Ore names: the brief's c:gems/lapis is written as minecraft:lapis_lazuli (Not a second copy rule). Recipe counts (Config.java 822) are not checked, so each ingredient is one. Armour 2, toughness 0, durability 77 for serious glasses are the vanilla GOLD helmet values (ArmorMaterial is not in the OpenBlocks Java). Writer A's folder was not opened.

## Resolution

### 2026-12-30T01:52:17Z · @conductor

Writer B contract files for serious_glasses (8 scenarios) and epic_eraser (8 scenarios) written from the Java; py -3 target/fleet/check_b.py reports only content-author notes (missing in the port) for
