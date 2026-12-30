---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-flux-events
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Flux events: lightning, effects, growth, weather

Run a queued event that is not a mob: lightning on a creature under open sky, an effect on up to 3 creatures, bone meal on the surface, rain or thunder, with the original messages and colours, and tell the logic whether it worked. Clamp the random offset to at least 1. Java bug not kept: with a base under 12 (8 for growth) the original's random offset fails and its event blocks the queue for good. An event that cannot run or fails leaves the queue. Test it: queue a minor event at a node of base 5 and another after it, for an effect and for growth; both must run. Done: scenarios for one effect, growth and the major Weather event pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: flux
Read first: spec Flux events
Java: AuraManager:739-791
Files: mods/thaumrust_3/hooks/src/glue/flux_events.rs

## Comments

### 2026-12-28T05:14:35Z · @hook-engineer

[hook-engineer] done: Flux events for lightning, effects, growth, rain and thunder run from the aura queue with the original messages, and the node pays only if they worked. Unit tests, clippy and both checks pass; no contract scenario has been played.
Files: mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: level_tick_post (server) -> glue::flux_events::run -> takes the event aura::tick gives, rolls its action, does it, calls aura::pay if it worked.
GAPS: none.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test flux_events: 8 passed; clippy shows nothing for flux_events.rs or lib.rs. The scenarios (effect, growth, major Weather) were not played: step 8.
TESTS: they run against a fake level, not the engine. Base 5: an effect, two growths and another effect one after the other, all work. They call the events directly; that the queue drops an event when it is taken is aura::next_event's (aura.rs), not tested here. Also: 3 creatures at most, reach, open sky, growth spread, weather only once, unloaded chunks, message colours.
FOR flux-5: act() in flux_events.rs answers false for Action::Wisp and Action::Mob; fill in that arm. Until then a third of all minor events (the wisps) and all mob events do nothing and cost nothing.
FOR aura_sync: lib.rs uses only ticked.event; ticked.update is still dropped there.
CHOICES THAT DIFFER FROM THE JAVA: (1) Growth: the original looks for the first block with air above from y 10 up, which can be a cave floor; here it is the ground under the leaves (MotionBlockingNoLeaves), then up through a plant on it, as the ticket says 'the surface'. (2) Growth works if the engine's bone meal grew something, so water can grow seagrass, which the original refused. (3) Weather lengths are my choice, from my memory of vanilla's ranges: rain 12000-23999 ticks, thunderstorm 3600-15599 ticks for both rain and thunder, as set_weather takes one time. (4) Armour stands are not creatures here. (5) An effect counts as worked even if the creature did not take it, as in the original.

## Resolution

### 2026-12-28T05:14:35Z · @conductor

Flux events for lightning, effects, growth, rain and thunder run from the aura queue with the original messages, and the node pays only if they worked. Unit tests, clippy and both checks pass; no cont
