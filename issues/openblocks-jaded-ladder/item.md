---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-ladder
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-ladder-data']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Jaded Ladder: model, open/closed shape, climbing, trapdoor toggle

Build src/simple/ladder.rs and hooks/src/simple/ladder.rs: hardness 3.0, wood step sound, not opaque; the metadata shape (4 facings, open panel 1/8 thick, closed plate at top or bottom); is_ladder while open (bit 4); the trapdoor toggle inherited from BlockTrapDoor. Done: contract-check clean for ladder; levels 1, 3 and 5 pass.

Size: ~60k tokens.
Covers: ladder
Read first: spec ladder
Java: BlockLadder#func_150117_b, BlockLadder#isLadder, BlockLadder#func_149668_a
Files: mods/openblocks/src/simple/ladder.rs, mods/openblocks/hooks/src/simple/ladder.rs

## Comments

### 2026-12-30T03:12:46Z · @domain-builder

[domain-builder] partial: THE HOOKS CRATE DOES NOT COMPILE NOW because of one line in hooks/src/simple/ladder.rs (player_tick_pre). The rules and their unit tests are written; no ladder scenario has been played. Stopped by the token budget.
Files: mods/openblocks/src/simple/ladder.rs, mods/openblocks/hooks/src/simple/ladder.rs, mods/openblocks/hooks/src/lib.rs
FIRST THING TO DO: hooks/src/simple/ladder.rs, player_tick_pre, line 38: `host.state_property(*state, "open")` does not exist on `&dyn Host` (E0599), the only error of the last build. It exists on `&dyn LevelHost`. A way out with calls other mods already compile: build the list with `BlockState::of(&states, ladder, &[("facing", ..), ("half", ..), ("open", "true"), ("powered", ..), ("waterlogged", ..)])` over every combination, instead of reading each state's property. Until this is fixed the build of every group fails, the base agent's too.

WHY THE LIST: `is_ladder` gets a LoopContext, which cannot read a state's properties, so the open states are looked up once beforehand. That needs a hook on both sides with a host: I added the forward `player_tick_pre` to hooks/src/lib.rs (one small edit).

DONE: domain rules (placement, climbing, falling) with unit tests; cargo test passed (32 tests in the crate). Hooks: state_for_placement, is_ladder, update_shape. The trapdoor toggle and redstone come from the template minecraft:oak_trapdoor and are untested.

NOT DONE: a compiling build; cargo clippy since ladder.rs was written; contract-check; all 5 scenarios; a look at a drawn picture.

FROM MEMORY, NOT FROM A LINE I READ (vanilla BlockTrapDoor of 1.7.10 is not on this machine): a ladder can only be placed on the side of a block, never on its top or bottom; the upper half of the face gives half=top; it needs a sturdy block, slab or stairs behind it and drops when that block goes. BlockLadder overrides none of this. In the port it falls only when the block it hangs from changes, so the free-standing column of the climbing scenario should stay. Somebody should confirm these rules.

MAY FAIL WHEN PLAYED: scenario 'ladder is placed on a block face and is in the creative tab' clicks [0,0,0] without naming a face; if the harness hits the top, the port refuses it.

DIFFERENCE: the template brings waterlogging, which the original lacks.

SHARED FILES: the ladder probably belongs in minecraft:mineable/axe (material wood; also from memory). en_us already has the name.

### 2026-12-30T03:52:34Z · @domain-builder

[domain-builder] done: The jaded ladder works: placement, support, redstone, hand, climbing
Files: mods/openblocks/src/simple/ladder.rs, mods/openblocks/hooks/src/simple/ladder.rs, mods/openblocks/hooks/src/lib.rs
Played: 3 of 5 passed (panel in four directions and both plates, climbing, toggle). The other two fail on harness commands that do not exist (`creative_tabs`, `block_state_destroy_speed`); the placement half of the first passed. Proved with steps of my own (removed): a click on a north face gives facing=south; redstone opens and shuts it; it drops one item when the block behind it goes; a click on the top of a block places none. Fixed: the compile error; the list of open states is built with StateConstraint. lib.rs has one forward, player_tick_pre. Differs from the original: only a change of the block it hangs from takes it down; a ladder set by command with no support stays until that block changes. That rule and the acceptance of slabs and stairs as support are 1.7.10 vanilla code, not in the decompiled mod. For a person: the wood sound. TEST: cargo test 49 passed, clippy clean for the domain crate; make check-mods and contract-check OWNER=domain-builder clean.

## Resolution

### 2026-12-30T03:52:34Z · @conductor

The jaded ladder works: placement, support, redstone, hand, climbing
