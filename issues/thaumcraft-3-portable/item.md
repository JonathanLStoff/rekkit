---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-portable-hole
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-config', '@thaumcraft-3-empty-4', '@thaumcraft-3-wand-4', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Portable Hole: charge, checks and tunnel

The item: charge from the aura, the count and its cost, the message, and create_hole with every check that stops it and the blacklist tag. The holes' own digging on and closing is be1-hole's, which calls create_hole. Vis comes from the aura system: call its functions, do not copy it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): use the config values in warded stone, Thaumonomicon and portable hole, then run the 5 L3 config scenarios (thaumcraft-3-use-2). Also left for it by others (detail in issues/<name>/item.md): call casting_wand::spend from what a wand pays for (thaumcraft-3-call-15). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): Hole needs a public age (thaumcraft-3-hole).

Size: ~130k tokens.
Covers: portable_hole
Read first: spec Portable Hole, Empty Space block entity
Java: ItemPortableHole:20-112, CommonProxy:209-212
Files: mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/content/data/thaumrust_3/tags/block/portable_hole_blacklist.json

## Comments

### 2026-12-28T17:06:53Z · @hook-engineer

[hook-engineer] done: Portable Hole item written: count, charge, message, sound, first hole through create_hole, recharge from the aura; Hole::age added. Compiled and unit tested, not played in the game.
Files: mods/thaumrust_3/src/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done. HOOKS: ItemPart on_item_use_first (server) -> world_wands::PortableHole -> tc::portable_hole::click: counts inward, takes 10 a block, tells when too little, opens the first hole, always plays the sound. inventory_tick (server) -> 1 vis gives 10 charge back at 10 or more wear, slots 0..36 and off hand. should_cause_reequip_animation (client) -> no bob while recharging. GAPS: none. CHECK: check-mods pass; agent-gate pass; rustfmt clean on my files; clippy has no warning in my files (8 in other files of the hooks crate); 14 portable_hole unit tests pass; hooks crate tests 375 pass, 1 fails (hilltop chest loot, not my file, see follow_up). contract-check fails for the mod with 118 problems, no line of it names the portable hole. No scenario was run, neither the 34 of the portable hole nor the L3 config one for its blacklist. CHOICES: works from the main hand only, like the Wand of Equal Trade (the original has no off hand). A creative player needs the charge but does not lose it; this is from my knowledge of 1.4.7 ItemStack.damageItem, whose Java was not in the brief and was not checked. When a hole opened the click ends with Fail (no swing), so the vanished block's own use does not follow; otherwise the block's own use follows as in the original. LINKED ISSUES: use-2: the config's portable_hole_blacklist is read on every count and hole (holes::ground), the reading was there already, the rule is now a tested function. call-15: nothing to do here, the item pays with its own charge and never with a wand's vis. thaumcraft-3-hole: Hole::age() is public and render_starfield.rs uses it; its helper and that helper's test are gone, the age is tested in src/portable_hole.rs. The tag file was right and is unchanged; a unit test compares its entries. ENGINE NOTE corrected in items.md: Pass from on_item_use_first lets the block's use follow (native_hooks/shared.rs:3495).

## Resolution

### 2026-12-28T17:06:53Z · @conductor

Portable Hole item written: count, charge, message, sound, first hole through create_hole, recharge from the aura; Hole::age added. Compiled and unit tested, not played in the game.
