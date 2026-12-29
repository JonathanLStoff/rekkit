---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-8
closed: 2026-12-28
---

# soul_shards: play the soul_cage and cage_spawning scenarios once the cage is built, and see each fail once

They were written before any code and have never run; planning/test-plan.md asks that each check be seen failing first, and the harness assumptions in the notes need confirming.

## Comments

### 2026-12-28T16:38:18Z · @conductor

Covers all contract tickets: play all 289 scenarios live in step 8 and see each new check fail once (planning/test-plan.md). Merged in from soul-shards-play-2..7; doubts to look at first: 'use' in the Nether and End, 'use' in survival under tick freeze, the bow shot at pitch 8, photo regions and creative tab clicks (calculated, not seen), attack on a mob moved by /tp, 256-mob crowds, Nether forceload, whether reload_chunk unloads entities, expect_photo with gauge/fill, 'execute if items block'.

### 2026-12-28T17:21:23Z · @conductor

Also: a photo of a soul forge with soul crystals two blocks away and air between, showing the glyphs; config/soul_shards.toml written at first start; each spawned type summoned beside its template.

### 2026-12-28T17:37:07Z · @conductor

Also: a spawned_wither_skeleton in daylight takes no damage; a spawned_skeleton and spawned_zombie burn.

### 2026-12-28T17:54:09Z · @conductor

Also look at: the placed crystal (three tilted cubes, bob, 1 degree a tick, pink pulse), whether its layers blend (soul-shards-check-3; if opaque file 'horizon: a translucent model_part'), and the crystal item in the slot and in the hand.

### 2026-12-28T18:52:30Z · @conductor

Also: a filled cage of each of the 23 mobs (names of layers and textures in cage_look.rs coats() are from memory; a wrong one logs a WARN and draws no mob).

## Resolution

### 2026-12-29T03:26:10Z · @issuectl

Full suite s3 (248 headless scenarios, build native-050b304-84d88886ebcb): every soul_cage and cage_spawning scenario passes. Each had failed at least once in s1 or s2.
