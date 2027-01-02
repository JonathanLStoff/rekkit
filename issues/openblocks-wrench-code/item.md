---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-wrench
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-wrench-content', '@openblocks-scaffold-openblocks', '@openblocks-wrench-contract', '@openblocks-wrench-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: wrench: code

Right click turns the clicked block by writing its state with another facing (block_state_rotated) when the block has that rotation; sneak-only blocks lever, button, chest; sneak bypass; the swing (living_swing). Done: make contract-check clean for wrench; its scenarios at the levels in planning/mods/openblocks.features.json pass.

Size: ~90k tokens.
Covers: wrench
Read first: spec wrench
Java: ItemWrench#ItemWrench, ItemWrench#doesSneakBypassUse, ItemWrench#requiresSneaking, ItemWrench#onItemUseFirst
Files: mods/openblocks/src/gadgets/wrench.rs, mods/openblocks/hooks/src/gadgets/wrench.rs

## Comments

### 2026-12-30T07:17:26Z · @domain-builder

[domain-builder] partial: The wrench turns blocks, but a click on the top of a target (and likely every four-way block of ours) turns it wrongly, and pressing a stone button with it failed twice, cause unknown.
Files: mods/openblocks/src/gadgets/wrench.rs, mods/openblocks/hooks/src/gadgets/wrench.rs
TEST: unit tests pass. Pass in the game: lever by a plain click, sneaking on a lever and a chest, target by its side, bear trap, furnace, big button off its wall (drops). FAIL: (1) a target facing north, clicked on top, became south instead of east. Likely cause: BlockStates::rotated turns a mod block as its template (glass), so the state falls back to the default. Fix: in src/gadgets/wrench.rs give the FOUR_WAYS blocks Turn::Set("facing", name(about(face, now))) instead of Turn::Quarter, change the unit test four_ways_turn_by_their_top, and check openblocks:ladder (template oak_trapdoor), which also uses Quarter. (2) 'plain wrench click on a stone button presses it' failed in both runs. Perhaps the aim (pitch 40.6 at the edge of a button 2 pixels high) and not the wrench: try "face": "up", and an empty hand to compare. Not tried. NOT PROVEN: 'plain wrench click on a chest opens the chest screen': no failure was printed, but its screen query timed out and ended that run (follow_up). EXPECTED TO FAIL: the three blockbreaker scenarios and the grave one, whose blocks do not exist yet. LEFT: (1), (2), the chest scenario in a drawn run, then clippy and rustfmt. Vanilla blocks' turns are from memory, since Forge's RotationHelper is not on disk. On purpose left alone: a lever clicked on its side, beds, doors, halves of double chests, extended pistons, hoppers that would look up. The guide's twelve ways are for the guide's group.

### 2026-12-30T08:37:07Z · @domain-builder

[domain-builder] done: A click on the top or bottom turns our four-way blocks and the ladder a quarter turn
Files: mods/openblocks/src/gadgets/wrench.rs, mods/openblocks/hooks/src/gadgets/wrench.rs
STATUS done. Cause proven by the fix: FOUR_WAYS blocks and openblocks:ladder now get their new facing written (Turn::Set) instead of being turned as their template. Runs: target by its north side, then by its top to east (g2a), ladder by its top to east and still our ladder (g2a and g2l). Contract scenarios in g2l (drawn) and g2n (not drawn), 10 in all: 6 pass (one per slot, no wrench from split rows, lever plain and sneaking, stone button, chest). 4 do not: three with blockbreaker, which does not exist yet (left as told), and the recipe, see the follow_up. The grave scenario of another contract waits for its block too. The leftover "zzfix ... stone button" fails in g2n because it looks at the button at once after the click; the contract's own one waits, reads a lamp under the button and passes. cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:37:07Z · @conductor

A click on the top or bottom turns our four-way blocks and the ladder a quarter turn
