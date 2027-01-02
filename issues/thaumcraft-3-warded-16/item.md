---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-owner-rules
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-iron', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-owned', '@thaumcraft-3-research-20', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded pearls and golem masters

Remove an ender pearl that appears within 5 blocks each way of an owned block and tell its thrower; refuse anyone but its owner who uses something on an iron guardian. If ent-golem-iron already refuses strangers, only check it. Done: both owner_protection scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: owner_protection
Read first: spec Warded objects destroy ender pearls, Owned blocks
Java: EventHandler:409-431, EventHandler:291-301
Files: mods/thaumrust_3/hooks/src/glue/owner_rules.rs

## Comments

### 2026-12-28T18:19:22Z · @hook-engineer

[hook-engineer] done: Ender pearls that appear within 5 blocks each way of a warded block are kept out of the level and their thrower is told; an iron guardian refuses every click of anyone but its owner. Wired in lib.rs; unit tests, clippy and checks pass. Not played; one guardian scenario needs a fix in body.rs first (follow_up).
Files: mods/thaumrust_3/hooks/src/glue/owner_rules.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: Hooks::entity_join_level -> owner_rules::destroys_pearl -> Flow::Cancel for minecraft:ender_pearl near any warded block (loaded pearls too, as in the Java), message dark purple italic to a player thrower. Hooks::entity_interact -> owner_rules::refuses, before golems::interact -> iron guardian with an Owner that is not the player: message, InteractionResult::Success, golem untouched (ent-golem-iron did not refuse strangers). It reads the saved Owner key, a name or a four-int UUID. GAPS: none in horizon. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test 484 passed (4 new); clippy -D warnings clean. NOT PLAYED, look at these first in step 8: (1) that the pearl item is still spent when the join is cancelled; (2) that the thrower is already set on the pearl at the join, else no message; (3) a cancelled join makes /summon report failure (horizon administration/commands/data.rs:2077), so the cube scenario's `ctl command summon` steps may see an error answer although the pearl is rightly gone. planning/mods/thaumrust_3.engine/entities.md was already over 16,000 characters (19,041) before my line.

## Resolution

### 2026-12-28T18:19:22Z · @conductor

Ender pearls that appear within 5 blocks each way of a warded block are kept out of the level and their thrower is told; an iron guardian refuses every click of anyone but its owner. Wired in lib.rs;
