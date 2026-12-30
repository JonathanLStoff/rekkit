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

# thaumrust_3: review the ear, levitator, doors, mirror, hungry chest, warded blocks, candles and the bore's shell

# thaumrust_3: review the ear, levitator, doors, mirror, hungry chest, warded blocks, candles and the bore's shell against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/arcane_{ear,levitator,bore,bore_base,bore_screen}.rs, src/magic_mirror, src/hungry_chest.rs, src/ward*.rs, src/brain_jar.rs, src/tallow_candle.rs, src/obsidian_totem.rs, src/nitor.rs and their glue under hooks/src/glue/blocks, with the glue of the arcane door and the pressure plate. target/fleet/progress/tc3-review-things.md has the notes of the reviewer before you.

Also settle: the arcane ear's instrument table; the explosion resistance of warded glass (999 or 599.4); do warded blocks survive what the Java says; hand mirror and magic mirror links across dimensions.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:50:35Z · @parity-critic

[parity-critic] partial: Compared with the Java: arcane ear, levitator, warding (keys, wand, restore), warded stone and glass, arcane door, arcane pressure plate, magic mirror with its transport, hand mirror screen, hungry chest. One medium and three low differences found, plus one low suspicion about the ear's instrument table that is not verified. Not reviewed: brain jar, warded jar, tallow candle, obsidian totem, nitor, and the bore's shell (arcane_bore, arcane_bore_base, arcane_bore_screen with glue). Stopped by the context limit.
REVIEWED, no difference beyond the follow_ups: src/arcane_ear.rs, arcane_levitator.rs, warding.rs, warded_glass.rs, magic_mirror/mod.rs and transport.rs, hungry_chest.rs, hand_mirror_screen.rs, arcane_door.rs, arcane_pressure_plate.rs, and the glue blocks/{arcane_ear,arcane_levitator,warding,warded_glass,warded_stone,arcane_door,arcane_pressure_plate,magic_mirror,magic_mirror_transport,hand_mirror_screen,hungry_chest}.rs. In glue/items/use_items.rs the hand mirror's use (290-371) was only seen as grep lines, not read. src/warded_stone.rs (domain: colours, tab rule) was not read.

NOT REVIEWED: brain_jar.rs (Java TileJarBrain:5-151, TileJar:5-60, BlockJar:11-200 were read, the port was not), warded_jar.rs, tallow_candle.rs, obsidian_totem.rs, nitor.rs, arcane_bore.rs, arcane_bore_base.rs, arcane_bore_screen.rs, each with its glue under hooks/src/glue/blocks. Their explosion resistance and hardness were not checked either, except the jars' (0.3 and 0.3, light 9: right).

QUESTIONS. (1) Ear's instrument table: the original's five (rock 1, sand 2, glass 3, wood 4, else 0; TileSensor:89-107) are right, and so are the 10-tick signal, the 64 blocks and the harp on hearing. The newer instruments are a port rule in the spec. The engine has the true instrument of every block state (horizon-world level/data.rs:1094) in block-behaviours.json, which I did not find inside horizon/, so the port's name list could not be checked against it: see the follow_up. (2) Warded glass is 999 and warded stone 599.4, and the JSON has both right: BlockCosmeticOpaque:113 and BlockWoodenDevice:136 return 999 raw, while BlockWarded:19 calls setResistance(999), which is 999*3/5. The arcane door also only has setResistance (BlockArcaneDoor:19), so it should be 599.4: follow_up. (3) Warded blocks survive what the Java says: by reading, any removal other than a creative player's break or the owner's wand is queued with its data and put back at the end of the level's tick, both door halves together (WorldTicker:76-98, 183-222). A warded block put in the same place is released, where the original would loop for ever. (4) Mirror links across dimensions, by reading: magic and hand mirrors name the dimension, load the other chunk on use, keep the link when the dimension cannot be had, and drop it when no mirror is there, as TileMirror and ItemHandMirror do.

CHECKS NOT RUN: make contract-check and make agent-gate. The task said not to run cargo, and the context limit came first. Everything here is from reading; nothing was run in the game. I passed the 150k tokens I was given to stop at: large files read in parallel.

VERDICT: fail (the levitator stack is a medium difference; the verdict covers only the reviewed part, the rest is open)

## Resolution

### 2026-12-28T21:52:17Z · @conductor

Part reviewed; the rest in tc3-review-shell.
