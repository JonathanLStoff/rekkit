---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-flux-mobs
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-angry', '@thaumcraft-3-firebat', '@thaumcraft-3-flux-4', '@thaumcraft-3-wisp', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Flux events: wisps, zombies, witches, firebats

Run the queued events that spawn: a wisp of the aspect at the node, an Angry Zombie, a witch and a Firebat near it, a Giant Angry Zombie 5 above the surface with its message. Zombie and Firebat (not the giant or witch) get Strength I for 32000 ticks. Spawn only where the mob fits and the chunk is loaded; clamp the offset to at least 1. A very low base must not block the queue: test a mob event at a node of base 5 with another event after it. Done: scenarios for a minor Death event and the moderate Death event pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): call firebat::spawn_firebat from the Rod of the Nine Hells and the flux events (thaumcraft-3-call-13); call spawn_firebat from the Rod of the Nine Hells and the flux events (thaumcraft-3-call-14); flux events call zombies::spawn_giant and zombies::spawn_angry (thaumcraft-3-flux-7); flux events must call zombies::spawn_giant and zombies::spawn_angry (thaumcraft-3-flux-9); run the due flux event from level_tick_post (thaumcraft-3-run-4); use the result of glue::aura::tick in level_tick_post (flux events and node sync) (thaumcraft-3-use-4). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: flux
Read first: spec Flux events
Java: AuraManager:793-876
Files: mods/thaumrust_3/hooks/src/glue/flux_events.rs

## Comments

### 2026-12-28T16:31:49Z · @hook-engineer

[hook-engineer] done: Flux events now spawn wisps, Angry Zombies, Giant Angry Zombies (with their message), witches and Firebats; unit tests pass, scenarios not played yet.
Files: mods/thaumrust_3/hooks/src/glue/flux_events.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: level_tick_post (server) -> glue::flux_events::run, already wired in lib.rs by an earlier ticket -> runs the due event; act() now also handles Action::Wisp and Action::Mob.
Rules: offset base/4/3, at least 1; chunk loaded; wisp at the node, not in peaceful, must fit; Firebat and witch need dark, room and no liquid; Firebat gets Strength I for 32000 ticks, the Angry Zombie gets it in zombies::spawn_angry; giant 5 above the heightmap top, message within 64 blocks.
TESTS: 15 flux_events tests pass, 7 of them new, among them each mob event at bases 0, 4, 5 and 11 with another event run after it. The contract notes' gaps (cap of 100, cost of 50, Pure events) already had unit tests in src/aura/flux.rs and flux_events.rs.
NOT RUN: no scenario was played, so the minor and moderate Death event scenarios are unconfirmed until step 8.
These left-over tickets are answered as far as flux events go: thaumcraft-3-flux-7, -flux-9, -flux-12, -run-4, -use-4. thaumcraft-3-call-13 and -call-14 are answered for the flux events only; the Rod of the Nine Hells was not looked at.
GAPS: no horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; clippy on the hooks crate finishes without errors, with 18 warnings in the crate.

## Resolution

### 2026-12-28T16:31:49Z · @conductor

Flux events now spawn wisps, Angry Zombies, Giant Angry Zombies (with their message), witches and Firebats; unit tests pass, scenarios not played yet.
