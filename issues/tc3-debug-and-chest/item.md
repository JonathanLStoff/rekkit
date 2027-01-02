---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: remove debug lines, hungry chest checks the discard

Two small things in `mods/thaumrust_3/hooks/src/glue/blocks/`:

1. `crucible.rs`: three temporary `log::info!("TC3DBG ...")` lines are left (about lines 242, 248 and 265). Remove them, and anything only they used. The crucible itself is right: it was played with them (a contact burns every 10 ticks); change nothing else there.
2. `hungry_chest.rs`, `eat()`: when nothing is left over it calls `entity.discard()` and ignores the answer, then fills the slots. If the engine refuses, the items double. Check the answer first, as the furnace and the crucible do. Add a test if the logic can be tested without a game.

Acceptance: `cargo test --locked` in `mods/thaumrust_3/hooks` passes; no `TC3DBG` in `mods/thaumrust_3`.

## Comments

### 2026-12-28T18:46:24Z · @hook-engineer

[hook-engineer] done: Removed the three TC3DBG lines from the crucible; the hungry chest now fills its slots only if the engine discarded the item.
Files: mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs
STATUS: done
HOOKS: block_entity_tick (hungry chest) -> eat() -> a refused discard logs an error and returns false before any slot is filled. Crucible behaviour unchanged; only the logs and the `took` binding they used are gone.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks: 505 passed; no TC3DBG in mods/thaumrust_3.
No test added: the change is only the answer of an engine call inside eat(), and the hooks crate has no fake host to refuse it. Not played in the game.

## Resolution

### 2026-12-28T18:46:25Z · @conductor

Removed the three TC3DBG lines from the crucible; the hungry chest now fills its slots only if the engine discarded the item.
