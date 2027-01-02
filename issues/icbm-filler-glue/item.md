---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:hook-engineer
---

# rustbm: multiblock filler cells act for their machine (click, break, pick)

## Description

## Comments

### 2026-12-28T11:43:27Z · @hook-engineer

[hook-engineer] partial: Multiblock filler cells now act for their owner on click (screen, missile insert, radar wrench) and break (owner removed with its drop, none in creative); pick is not done because no Horizon hook was found.
Files: mods/icbm/hooks/src/glue/filler.rs, mods/icbm/hooks/src/glue/mod.rs, mods/icbm/gen_contracts_contraption.py, planning/mods/icbm.contract/multiblock_filler.json
HOOKS: BlockPart on rustbm:multiblock_filler (filler.rs register). use_without_item -> owner -> open_menu(owner). use_item_on -> radar owner: wrench toggles emitAll on the owner; platform owner: one missile from hand into empty slot 0, then consume_held; else None. on_destroyed_by_player -> owner -> level.destroy_block(owner, drop = !creative, no tool, collect), returns None so the filler goes by default removal. The owner's pre_remove already queues its cells and the tick clears only cells still FILLER; a filler whose owner is gone does nothing, so no loop. owner(): scans 5x5 across and 4 down; a candidate counts only if its cells contain this cell exactly. Platform and frame read the saved 'cells' int array (key copied from launcher.rs); radar recomputes its 3x3 layer above (radar.rs cells_above is private). machine.rs unchanged. CHECK: make check-mods MOD=rustbm pass; make agent-gate MOD=rustbm pass; bash scripts/qa/lint_hooks.sh rustbm exit 0. Contract: multiblock_filler has 7 scenarios, 3 new (platform break clears platform and cells and leaves one item entity; right click opens platform menu; two side-by-side platforms, break one leaves the other). UNPROVEN: the 3 new scenarios were not run by the harness. The 'one platform item' check uses expect_entity minecraft:item ==1, which does not check the item id; 'survival' is the harness default, no mode key used.
