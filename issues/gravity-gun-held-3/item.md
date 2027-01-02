---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: held_model.rs is not rustfmt clean

make hooks-cargo MOD=gravity_gun CMD="fmt -- --check" fails on the array in the test other_properties_are_left_alone (line 57). It was there before this ticket.

## Resolution

### 2026-12-28T19:44:38Z · @conductor

Formatted; agent-gate checks the hooks' format and passes.

### 2026-12-28T23:46:46Z · @conductor

held_model.rs is rustfmt-clean; the gate checks it. (The later partial reports filed here were about held things between levels, tracked in gravity-gun-held-2.)

## Comments

### 2026-12-28T21:45:16Z · @subagent

[subagent] partial: Thrown things, the pull and the spiders now run in the tick of the level they are in, after the holding there. Not played yet.
Files: mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/held.rs, mods/gravrust_gun/hooks/src/thrown.rs, mods/gravrust_gun/hooks/src/pull.rs, mods/gravrust_gun/hooks/src/spiders.rs
STATUS: partial until played
HOOKS: level_tick_post -> per level: holding, thrown things, pull, spiders. server_tick -> trip time limits, and drops list entries that no level's tick found for 2 server ticks; it moves nothing.
A thrown thing that changes level between two levels' ticks is ticked once per server tick. A creeper's gun note goes when its flight ends. A puller who changes level ends the pull, whichever level ticks first.
A thrower who is in another level is not named as the source of the blow.
CHECKED, NO CHANGE: keys.rs (the engine runs a payload with the sender's own level in place, raw_inbox.rs as_payload_sender), zombies.rs (entity_tick_pre, own level), lightning.rs (the struck entity's event), kick.rs (client only).
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks tests 93 pass. They cover the bookkeeping, not the engine calls.
Closes the first follow_up of gravity-gun-held-2; its horizon doc follow_up is repeated here.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
