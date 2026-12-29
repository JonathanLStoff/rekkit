---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-7
labels:
- step:7
- mod:oxidized_shards
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: parity recheck

Recheck mode over the whole mod (code, content, asset-map.json) after the corrections of today. Read `git log --oneline -12` 's areas through the files, not the history.

First: is every finding below really fixed, against the spec and the Java (D:/Programming/rekkit/assets/decompiled/soulshards)?
1. A special cage shows the plain mob. 2. A wave lost to distance, a full crowd, the entity cap or a missing kind does not count its tick; one stopped by the signal or a bad place does. 3. Slime and magma cube keep the tested size; peaceful, superflat, bat season readings are real. 4. A cage-made zombified piglin is grown and rides nothing; other piglins are untouched. 5. The forge's front does not go dark for one tick between two fuels. 6. An ocelot needs room (liquid too). 7. Two soul shards combine in an anvil by vanilla's rule; grid and grindstone refuse. 8. A kill by minecraft:player_explosion gives no soul. 9. between_Tiers has one default and a test from the config to a shard's gain. 10. The entity cap: 200 cage-made mobs within 128 blocks, tier 3 and up, counted only when a wave is due.
Then: did a correction break something next to it, and does planning/classic-bug-policy.md (its entry "Soul Shards" and the universal rules) hold everywhere?
Then: asset-map.json (every source and target exists, credits name Soul Shards by ShadwDrgn), language names, loot tables, tags, recipes once over.

Known, not findings: the creative tab's file is still called soul_shards.json (waiting for a person's approval); horizon-registry.toml's readme line is the scribe's in step 9; nothing has been played yet (step 8).
Accepted: today's furnace list for shift-click; the new shard drops at the player's exact place; a negative between_Tiers becomes 200; the forge resets progress above a new input's time; the forge's front goes dark a tick after the last smelt; the crystal item stands still; the slime has no clear outer cube.

## Resolution

### 2026-12-28T20:07:09Z · @conductor

Critic's verdict: fail, 1 blocker (the End's sky light), 5 minor. In oxidized-shards-end-sky, -end-scenarios and the spec (cap and split slimes accepted; hook table corrected).
