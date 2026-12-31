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

# thaumrust_3: review the aspect tables and the remaining item glue

# thaumrust_3: review the aspect tables and the remaining item glue against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/aspects/{table,objects_mods,bonus}.rs, hooks/src/glue/{derived_aspects,aspect_table,aura_render}.rs, hooks/src/glue/items/use_items.rs, shoot_frost_shard in hooks/src/glue/items/attack_wands.rs. target/fleet/progress/tc3-review-wands.md has the notes of the reviewer before you.

Also settle: light 9 on the jars; the arcane ear's instrument table; does every hook of the mod check its namespace (`<id>:`) before acting (read the registrations in hooks/src/lib.rs and glue/mod.rs).

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:45:31Z · @parity-critic

[parity-critic] partial: Aspect tables, recipe derivation, bonus aspects, use_items and shoot_frost_shard compared with the Java: one low-severity bug (stone pressure plate). aura_render mostly compared. Stopped at the 200k context limit before the three 'also settle' questions were answered and before contract-check and agent-gate were run.
Compared by reading, nothing run. No difference found in: aspects/table.rs, aspects/bonus.rs, aspects/objects_mods.rs, aspects/derive.rs, glue/derived_aspects.rs, glue/aspect_table.rs, data item_aspects/{own,vanilla_plain}.json, glue/items/use_items.rs (one open point below), shoot_frost_shard (it is in glue/entities/projectiles.rs:333; attack_wands.rs only calls it). item_aspects/vanilla_complex.json has the one bug in the follow_up. The vanilla obfuscated names (amq.*, up.*, ll.*, xc.*) were read from the reviewer's knowledge of 1.4.7, not from a mapping file. objects_mods.rs leaves out xychorium/xychoridite and natural aluminium (Config:2970-3021); there is no mod for them under mods/, so not filed.

LEFT, not settled:
1. use_items.rs refusal() (:83) names only thaumrust_3:arcane_worktable, but TileInfusionWorkbench also extends TileMagicWorkbench (ItemGolemPlacer:129), so the infusion altar must be refused too. Only a bug if the altar answers the ITEMS capability; the check for that was refused by the budget hook.
2. aura_render.rs: not compared with RenderEventHandler#renderLast:141-165 (depth and blend state), UtilsFX#renderFacingQuad (half size, colour alpha: Java sets glColor alpha 0.1, the port draws white at full alpha; turn direction) and KnownNodes::ease (Java: /50 x partialTicks each frame).
3. Light 9 on the jars: not looked at.
4. The arcane ear's instrument table: not looked at.
5. Namespace check: every method in hooks/src/lib.rs was read and only forwards to glue functions; whether each of those checks its id first was confirmed only for projectiles::tick and ::impact, use_items::model_property and the aspect_table loader. All others are open.
6. make contract-check and make agent-gate: not run.

VERDICT: fail (one low bug, and the review is incomplete)

## Resolution

### 2026-12-28T21:45:57Z · @conductor

Reviewed; open points in tc3-aspect-points.
