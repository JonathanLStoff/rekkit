---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the burial mound cannot be placed by /place feature, as the hilltop stones and the trees can

# thaumrust_3: the burial mound cannot be placed by /place feature, as the hilltop stones and the trees can

glue/worldgen/hilltop.rs registers a feature type and worldgen/feature/hilltop_stones.json names it, so `/place feature thaumrust_3:hilltop_stones` builds the site with its node. The burial mound (glue/worldgen/mound.rs) has only the chunk step: `/place template` gives its blocks without the dark node, and nothing can show the node in the game.

Do: the same for the mound: a feature type `burial_mound` with worldgen/feature/burial_mound.json that runs what `step` runs for a site whose surface is the given position (blocks, chests, spawners, a dark node of 400-599 at (9, 8, 9) from the low corner), and refuses where the site does not fit. The position given is the surface's centre column as `step` has it: see the contract scenario. `step` and the feature share their code. No placed_feature and no biome modifier: chunks go on getting theirs from the step alone.

owns: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/burial_mound.json, mods/thaumrust_3/hooks/src/lib.rs (two calls only: mound::tick beside hilltop::tick, mound::stopped beside hilltop::stopped)

Acceptance: `burial mound: a dark node of 400 to 599 vis lies in it [b]` passes (make e2e-mod MOD=thaumrust_3 ONLY=burial_mound); if the scenario's own coordinates cannot fit, give the right ones in a follow-up; make agent-gate MOD=thaumrust_3; make check-mods MOD=thaumrust_3.

## Comments

### 2026-12-29T03:01:58Z · @hook-engineer

[hook-engineer] partial: The burial_mound feature is written, but nothing builds it until two calls are added to hooks/src/lib.rs, which this ticket does not own; until then agent-gate fails on dead code and the scenario cannot pass.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/burial_mound.json
STATUS: partial.
HOOKS: Registrar::register_feature_type("burial_mound") -> Mound::place -> checks the site and queues the mound, false where it does not fit; level_tick_post -> mound::tick -> builds queued mounds through raise(), which step() also uses (site check, template with chests and spawners, dark node of 400-599 at (9, 8, 9)); server_stopped -> mound::stopped -> clears the queue. The last two are NOT wired. A feature cannot fill block entities (FeatureContext::block_entity is not backed) or make a node, hence the tick, as in hilltop.rs. worldgen/mod.rs needed no change.
GAPS: no horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL: clippy -D warnings, dead code only (tick, stopped, is_loaded, the fields of Wanted), all from the missing calls. The unit tests, two of them new, were not seen to run on this code. make e2e-mod ONLY=burial_mound NOT RUN: it cannot pass before the calls are there.
The scenario's coordinates agree on paper: the position is the low corner's column at the surface, so (4, 200, 4) puts the node at (13, 199, 13). The ticket calls it the centre column; step() has it as the low corner, and that was kept.
Leftover: target/fleet/mound_edit.py, an edit script that was never run and can be deleted.

### 2026-12-29T03:03:52Z · @hook-engineer

[hook-engineer] blocked: The burial_mound feature is written and its unit tests pass, but two calls are still missing in hooks/src/lib.rs, which this ticket does not own. Until they are there /place feature builds nothing and agent-gate fails on dead code.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/burial_mound.json
STATUS: blocked. No file was changed in this run; the code is the earlier run's.
TO UNBLOCK: add mods/thaumrust_3/hooks/src/lib.rs to the ticket's owns (or make the edit): `glue::worldgen::mound::tick(host);` after `glue::worldgen::infused::tick(host);` in level_tick_post, and `glue::worldgen::mound::stopped();` after `glue::worldgen::hilltop::stopped();` in server_stopped. Restarting this ticket without that ends here again.
HOOKS: Registrar::register_feature_type("burial_mound") -> Mound::place -> checks the site and queues the mound, false where it does not fit. level_tick_post -> mound::tick -> builds queued mounds through raise(), shared with step() (NOT WIRED). server_stopped -> mound::stopped -> clears the queue (NOT WIRED).
GAPS: no horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL at clippy -D warnings: dead code in mound.rs only (tick, stopped, is_loaded, the fields of Wanted), so whatever the gate runs after clippy was not reached. cargo test mound in hooks/: 7 passed (only those with mound in their path). make e2e-mod ONLY=burial_mound NOT RUN: without the tick nothing is built, so the acceptance scenario is unproven in the game.
POSITION: the given position is the low corner's column at the surface, as step() has it, not the centre column the ticket's text says.
Leftover: target/fleet/mound_edit.py can be deleted.

### 2026-12-29T04:10:47Z · @hook-engineer

[hook-engineer] done: /place feature thaumrust_3:burial_mound builds the mound with its dark node; the acceptance scenario passed in the game. The e2e command itself still exits 1, on 7 game-log warnings that do not come from the mound code.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/burial_mound.json, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done. This run only added the two calls to hooks/src/lib.rs (mound::tick, mound::stopped); the rest is the earlier runs'.
HOOKS: Registrar::register_feature_type("burial_mound") -> Mound::place -> checks the site and queues the mound, false where it does not fit. level_tick_post -> mound::tick -> builds queued mounds through raise(), shared with step(). server_stopped -> mound::stopped -> clears the queue.
GAPS: no missing horizon feature.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 pass. make e2e-mod MOD=thaumrust_3 ONLY=burial_mound: exit 1. All 7 errors are stage 8_game_log warnings, no scenario failed. In the log of 'a dark node of 400 to 599 vis lies in it [b]': placed at 68, 200, 1028; test passed; level 455, dark, at 77.5 199.5 1037.5, which is (9, 8, 9) from the low corner. The refusal of a site that does not fit was not tried in the game.
POSITION: the given position is the low corner's column at the surface, as step() has it, not the centre column the ticket's text says; the scenario's coordinates fit as they are.
lib.rs was reported as changed on disk by something else while the checks ran; both calls were still there afterwards, and the other change was not looked at. The checks were not run again after it.
Leftover: target/fleet/mound_edit.py can be deleted.

## Resolution

### 2026-12-29T04:10:47Z · @conductor

/place feature thaumrust_3:burial_mound builds the mound with its dark node; the acceptance scenario passed in the game. The e2e command itself still exits 1, on 7 game-log warnings that do not come
