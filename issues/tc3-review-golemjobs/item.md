---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the golems' jobs and darts

# thaumrust_3: review the golems' jobs and darts against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3/hooks/src/glue/entities/golems): goals_common.rs, errand.rs, supply.rs, provide.rs, harvest.rs, water.rs, essence.rs, darts.rs, lid.rs, gather.rs from its Fetch goal on, and the rules they call in src/golems. target/fleet/progress/tc3-review-living.md has the first reviewer's notes.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:36:47Z · @parity-critic

[parity-critic] partial: Every golem job but the darts was compared with the Java: three differences found (1 medium, 2 low). darts.rs was not read: the context limit was reached first.
Compared, no difference beyond the follow_ups: goals_common.rs (AIReturnHome, AIAvoidCreeperSwell, AIOpenDoor, AIDoorInteract, the goal priorities of all golem classes), errand.rs, src/golems/supply.rs, the golem questions in src/marker.rs (Utils container searches), provide.rs, supply.rs, water.rs, essence.rs, harvest.rs, gather.rs, lid.rs.

NOT DONE: darts.rs, all of it, against AIDartAttack, EntityDart and the dart parts of EntityGolemWarrior. make contract-check and make agent-gate were not run: the context limit came first, and the conductor asked for no cargo while others edit. Nothing was tried in the game; all findings come from reading.

From memory, not from the decompiled tree: Forge 1.4.7's default furnace sides (top input, bottom output, sides fuel) and that cactus and glass let light through in 1.4.7.

VERDICT: fail (one medium bug open, and the darts are unreviewed)

## Resolution

### 2026-12-28T21:37:08Z · @conductor

Reviewed; darts.rs goes to tc3-review-golemlook.
