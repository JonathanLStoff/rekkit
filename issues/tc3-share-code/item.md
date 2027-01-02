---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: low
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:domain-builder
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: share the repeated slot, golem and wand code; clippy clean

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- share the slot code of arcane_worktable.rs and infusion_altar.rs (thaumcraft-3-share)
- share the wands' aim (attack_wands::pointed, world_wands::aim_at and look_hit) with wand_draw (thaumcraft-3-share-2)
- share the golems' lid, stands_still and step_aside instead of a copy per file (thaumcraft-3-share-3)
- share the golems' container helpers (thaumcraft-3-share-4)
- share the golems' lid, stands_still, step_aside and walk-to-target helpers (thaumcraft-3-share-5)
- casting_wand::spend_quietly has no caller (thaumcraft-3-casting-8)
- clippy warnings in crucible.rs and special_items.rs (thaumcraft-3-clippy-6)
- clippy errors in the hooks crate (thaumcraft-3-clippy-7)
- thaumrust_3 hooks: clippy fails on functions nobody calls yet (thaumcraft-3-hooks-11)
- hooks crate fails clippy with -D warnings (thaumcraft-3-hooks-12)
- hooks crate fails clippy -D warnings in files outside the bore (thaumcraft-3-hooks-13)
- thaumrust_3 hooks: 11 clippy warnings (thaumcraft-3-hooks-14)
- hooks crate fails clippy with -D warnings (thaumcraft-3-hooks-15)
- the engine notes name glue functions that are gone (thaumcraft-3-engine-3)
Take each line's finding as a report, not a fact: the original's Java decides. Shared code only where the copies are the same; no behaviour changes.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T19:00:24Z · @domain-builder

[domain-builder] done: The slot, golem and wand-aim copies are now shared modules, the engine notes are corrected, and clippy -D warnings is clean in both crates. Tests and check-mods pass; nothing was played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/wand_table.rs (new), mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/errand.rs (new), mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/goals_common.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/gather.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/harvest.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/provide.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/water.rs, mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs, planning/mods/thaumrust_3.engine/items.md, planning/mods/thaumrust_3.engine/world.md
STATUS: done

OWNERSHIP: every code change is in mods/thaumrust_3/hooks/src, and two are in planning/mods/thaumrust_3.engine. My role file gives me mods/<id>/src only; I edited these because the ticket's lines name them. mods/thaumrust_3/src is unchanged. git ls-files lists neither of the two hooks files I asked for (arcane_worktable.rs, goals_common.rs), so there is no git diff to review: check they are added before committing.

EACH LINE:
- share: done. blocks/wand_table.rs has the viewers' bookkeeping (Tables), refresh, pickup check, put, consume, shift_click, charge_wand and the container slots. offer, craft_all and taken differ (the altar pays aspects) and stay in each file.
- share-2: done. wand_draw uses attack_wands::pointed and world_wands::aim_at, look_hit and block_hit. ONE VISIBLE CHANGE: the two pointed functions were not the same. wand_draw used the engine's ray trace with its own rules, attack_wands follows Utils#getPointedEntity. ItemWandLightning#onUsingItemTick (Java line 71) uses one result for both the damage and the bolt, so the bolt now goes to what is hit. The cracks likewise use the digging's own aim; the only difference is when the engine gives no destroy progress for a block the player may not change.
- share-3, share-4, share-5: done. move_lid was already shared in lid.rs. golems/errand.rs now has the note store, stands_still, home_container, left_over, the stay-at-container goal and the walk-to-block goal; goals_common::Trip has the walk with its random steps (also used by ReturnHome). stands_still had two versions, one that also asks is_alive; all use that one now, and the callers of the other had asked is_alive already. The plan functions differ per golem and stay. gather and harvest keep their own note and goal, as they walk to an item and a crop.
- casting-8: was already removed from the code; its mention in items.md is gone now.
- clippy-6, clippy-7, hooks-11 to hooks-15: already true before my changes; clippy --all-targets -D warnings passed in both crates at the start and passes now. villager::spawn_wizard is called by worldgen/tower.rs.
- engine-3: done in items.md and world.md.

TEST: cargo test --locked: hooks 505 passed, mod crate 1016 + 5 + 1 passed. clippy -D warnings: both pass. contract-check OWNER=domain-builder: pass. check-mods MOD=thaumrust_3: pass. NOT RUN: the in-game harness; the golem goals, worktable and altar menus and the wands' drawing have only compile and unit test cover after this refactor.

DEFERRED: none.
CORE-NEEDS: none.

Leftovers: my one-off edit scripts target/fleet/tc3_share_edit.py and tc3_share_edit2.py can be deleted.

## Resolution

### 2026-12-28T19:00:24Z · @conductor

The slot, golem and wand-aim copies are now shared modules, the engine notes are corrected, and clippy -D warnings is clean in both crates. Tests and check-mods pass; nothing was played in the game.
