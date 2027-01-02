---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the jars, candles, totem, nitor and the bore's shell against the Java

# thaumrust_3: review the jars, candles, totem, nitor and the bore's shell against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/brain_jar.rs, src/warded_jar.rs, src/tallow_candle.rs, src/obsidian_totem.rs, src/nitor.rs, src/arcane_bore.rs, src/arcane_bore_base.rs, src/arcane_bore_screen.rs, src/warded_stone.rs, each with its glue under hooks/src/glue/blocks, and the hand mirror's use in hooks/src/glue/items/use_items.rs.

Java: TileJarBrain, TileJar, TileJarFillable, BlockJar, BlockCandle, BlockCosmeticSolid, BlockNitor, TileNitor, TileArcaneBore, TileArcaneBoreBase, ContainerArcaneBore, GuiArcaneBore, BlockWoodenDevice, BlockWoodenDeviceItem.

Also settle: the four pieces of the infernal furnace and the infusion altar a 1.4.7 piston could push are left immovable on purpose, no finding.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T23:35:39Z · @parity-critic

[parity-critic] done: Jars, candles, totem, nitor, the bore's shell, warded stone and the hand mirror's use compared with the Java by reading, not in game. No high or medium finding; one low finding (not confirmed against Forge) and three nits. contract-check and agent-gate pass.
Files: target/fleet/progress/tc3-review-rest.md
LOW: mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs:45-54 (solid_top) refuses a candle on the arcane bore base and on the infernal furnace's walls: both use the glass template, so they conduct no redstone. Java: BlockCandle:26-28 asks World#v, and isBlockSolidOnSide is true for BlockWoodenDevice:249-252 (meta 4) and BlockArcaneFurnace:164-166 (meta not 0). Holds only if Forge 1.4.7's World#v asks isBlockSolidOnSide; the decompiled tree has no Minecraft source, so this is from memory. Fix: accept those two blocks by id. NITS, no fix needed: (1) glue brain_jar.rs sees() measures 6 blocks to the player's feet; a 1.4.7 client's posY is the eyes (TileJarBrain:60; from memory). (2) src/arcane_bore_dig.rs:181 Digger::face keeps the target when a wand is used on the side the bore already faces; Java setOrientation:496-540 always resets. (3) glue arcane_bore_base.rs turn() plays the sound to everyone near; Java only on the clicking client (ItemWandCasting:195, 204). NOT COVERED: the digging itself (arcane_bore_dig) beyond the Charging/Repair periods and the turn reset, the animated renderers, the shared warding rules, and the mirror transport beyond its constants and the hand mirror's calls. The immovable furnace and altar pieces are no finding, as the ticket says.

## Resolution

### 2026-12-28T23:35:39Z · @conductor

Jars, candles, totem, nitor, the bore's shell, warded stone and the hand mirror's use compared with the Java by reading, not in game. No high or medium finding; one low finding (not confirmed against
