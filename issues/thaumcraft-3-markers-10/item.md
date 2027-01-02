---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-marker
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-markers-7', '@thaumcraft-3-markers-8', '@thaumcraft-3-markers-9', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Markers: the golem lookup

The list of loaded markers per dimension and colour, their neighbouring containers, water and jars, and which side is touched, as functions the golem goals call. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: white_marker, orange_marker, magenta_marker, light_blue_marker, yellow_marker, lime_marker, pink_marker, gray_marker, light_gray_marker, cyan_marker, purple_marker, blue_marker, brown_marker, green_marker, red_marker, black_marker, golems
Read first: spec Marker block entity, Golems
Java: TileMarker:56-106, TileMarker#getAdjacentWater
Files: mods/thaumrust_3/src/marker.rs, mods/thaumrust_3/hooks/src/glue/blocks/marker.rs

## Comments

### 2026-12-28T07:26:56Z · @domain-builder

[domain-builder] done: Markers keep a per-dimension list of themselves with neighbouring containers, water and jars; golem goals can query it by colour, range and touched side. Compiled and unit tested, not played.
Files: mods/thaumrust_3/src/marker.rs, mods/thaumrust_3/hooks/src/glue/blocks/marker.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test (537 passed), cargo clippy --all-targets -D warnings on the domain crate (clean), make contract-check OWNER=domain-builder (matches). Hooks crate: cargo clippy without tests compiles; the only warning in marker.rs is that `around` is unused until the golem goals call it. With --all-targets the hooks crate did not build at the time, because of glue/blocks/render_starfield.rs (linked_facing missing in its tests), so the hooks tests were not run. No scenario was played.

HOW TO USE (goals): glue::blocks::marker::around(cx.host(), level, feet) gives the markers within 40 blocks, nearest first. Then tc::marker: containers / containers_beside, jars / jars_beside, nearest_water / water_beside, marked_sides, stone_slot_color (advanced stone golem), container_range, walk_range. Marked.side is the container's side the marker touches. Contents, room and jar amounts are the caller's to check.

HOW IT WORKS: each marker's block entity tick puts it on the list and looks at its neighbours on its first tick, after a neighbour change and every 100 ticks. A golem's look drops markers that are unloaded or gone; server_stopped clears the list. Nothing is saved.

SPEC QUESTION SETTLED: class anr is the furnace (the white marker contract scenario agrees): only markers above or below it count. Blast furnace and smoker are treated the same (our choice, not in the original).

DIFFERENCES FROM THE JAVA: no 20 tick delay before a marker is listed; each found container carries its own marker's side (the Java keeps only the last marker, so an earlier container could get side UNKNOWN); markers are visited nearest first instead of in hash order. Cauldrons are not water tanks (no tile entity in the original).

ASSUMPTION: jars are recognised by the block id thaumrust_3:warded_jar. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:26:56Z · @conductor

Markers keep a per-dimension list of themselves with neighbouring containers, water and jars; golem goals can query it by colour, range and touched side. Compiled and unit tested, not played.
