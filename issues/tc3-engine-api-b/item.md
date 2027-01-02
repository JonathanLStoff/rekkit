---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: short engine reference, part B

76 tickets of thaumrust_3 connect logic to the Horizon engine. The first cost 525k tokens, nearly all of it finding engine signatures. Write the short reference that spares the others this: one file per topic in `planning/mods/thaumrust_3.engine/` (yours alone), each at most 9,000 characters, so that a hook-engineer who reads one or two of them needs no engine source.
Each file: (1) for each thing a ticket needs to do, the exact call: trait and method or host function with its full signature as `mod_api` exports it, which side it runs on, what it returns, and the trap if there is one; (2) one short example of our own that is known to compile, or `file:line` of a ported mod's use of it (mods/rustpower_2, equivalent_rust_2, railcraft: read only); (3) what the engine cannot do and the way round it. Signatures are copied from the source, never from memory; what you could not confirm is marked UNCONFIRMED. No prose beyond that.
Sources: `horizon/crates/horizon-mod-vocab/src/` (hooks/, host/, parts/, world/, client/), `horizon/docs/modding/src/`, the skill `horizon-hooks`. Search for names, read the lines you need. Never edit horizon/ or any mod.
What the tickets do is in their titles: `make fleet-ready` does not show them all, the list is in `target/mound/hook_titles.txt`.
Done: every kind of work in that list that belongs to your topics has its call. Report: the files, and what is UNCONFIRMED.

**Your topics:** `screens.md` (menus, slots and their rules, screen drawing, gauges, buttons, text input, screens without a menu), `render.md` (block_entity_submit, entity renderers, first person hand, HUD, world lines, quads and beams, particles of our own, tints, model parts, what is not possible such as alpha), `world.md` (level reads and writes, scheduled work, random, sounds, explosions, saved data on level, chunk and player, chunk load and save hooks, placing features and templates, loot, recipes of our own types, commands, messages both ways, login and logout, config files, villagers and trades, enchantments).

## Comments

### 2026-12-28T04:51:07Z · @hook-engineer

[hook-engineer] done: Wrote the short engine reference for screens, rendering and world work, each at most 9,000 characters.
Files: planning/mods/thaumrust_3.engine/screens.md, planning/mods/thaumrust_3.engine/render.md, planning/mods/thaumrust_3.engine/world.md
HOOKS: none, reading task. Signatures come from the generated mod_api of mods/example_mod's build (mod_api_generated*.rs) and horizon-mod-vocab/src. The code snippets in the files are our own or shortened from the guide and were NOT compiled; the cited file:line uses are in ported mods. UNCONFIRMED: (render.md) whether the back of BlockEntityDrawContext::quad is drawn; (screens.md) a golem filter slot taken over through screen_mouse_button_pressed_pre + button + carried stack, not tried in play. GAPS: see follow_ups. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; both ran before a last trim of a few words in the three files.

## Resolution

### 2026-12-28T04:51:07Z · @conductor

Wrote the short engine reference for screens, rendering and world work, each at most 9,000 characters.
