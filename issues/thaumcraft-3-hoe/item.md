---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-tool-hoe
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-shovel', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hoe of Growth

3x3 tilling, bone meal, growing the greatwood and silverwood saplings through the trees' functions (ore and tree generation part). Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call the wisps and arcs from the nitor and the infusion altar, and the sparkle from the Hoe of Growth (thaumcraft-3-call-16). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: hoe_of_growth
Read first: spec Hoe of Growth
Java: ItemElementalHoe:39-84
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs

## Comments

### 2026-12-28T16:53:36Z · @hook-engineer

[hook-engineer] done: Hoe of Growth tills the 3x3, works as bone meal for 5 wear and grows greatwood (20) and silverwood (150) saplings, with sparkle and sound. Compiled and unit-tested; no scenario has been played yet.
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/src/items/growth_hoe.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/hoe_of_growth.json, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart::use_on (part of thaumrust_3:hoe_of_growth only, main hand) -> Growth in glue/items/tools.rs, registered in tools::register -> server: tills each of the 9 places through LevelRef::block_transform + set_block (1 wear, till sound, loot of rooted dirt, sparkle); if none, LevelRef::bone_meal (5 wear); else magical_saplings::grow_greatwood / grow_silverwood (20 / 150 wear, paid also when no tree fits, refused when less is left), sparkle and the wand sound at 0.75. Sneaking returns None on both sides, so the game's own hoe tills one block. The client answers Consume, the server SuccessServer when something was done, as the shovel does.
DATA: hoe_of_growth.json now has thaumium_hoe's tool and weapon components: no mining speed, no wear from hits or mined blocks (thaumcraft-3-hoe-2).
CHOICES: block_sparkle (colour 0) goes through the shared message, which always draws 5 sparkles; the original draws 2 on tilled or tree-grown blocks and 3 on bone meal. Bone meal is the game's present one (as in flux_events). Dirt kinds the present hoe can till but 1.4.7 did not have are tilled too.
GAPS: no horizon gap found.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass (its first run failed on thaumrust_3.hmod being in use by another process, the two later ones passed); cargo test of the mod crate pass, 3 new tests in growth_hoe.rs; clippy has no warning in tools.rs (10 in other files); cargo fmt clean for hooks. make contract-check exits 1 with 118 problems in the mod, none of which names the hoe.
NOT TESTED: the 18 hoe scenarios and the particles one ('hoe sparkles on all, not on minimal') were not played; tilling, wear, anvil repair, Repair and the sparkle are unconfirmed in the game.
LEFTOVER: target/fleet/hoe_patch.py is an unused scratch script, never run; it can be deleted.

## Resolution

### 2026-12-28T16:53:36Z · @conductor

Hoe of Growth tills the 3x3, works as bone meal for 5 wear and grows greatwood (20) and silverwood (150) saplings, with sparkle and sound. Compiled and unit-tested; no scenario has been played yet.
