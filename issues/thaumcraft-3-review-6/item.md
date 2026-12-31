---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the jars, candles, totem, nitor and the bore's shell against the Java

The rest of tc3-review-blocks, for a fresh parity-critic: src/brain_jar.rs, warded_jar.rs, tallow_candle.rs, obsidian_totem.rs, nitor.rs, arcane_bore.rs, arcane_bore_base.rs, arcane_bore_screen.rs and warded_stone.rs, each with its glue under hooks/src/glue/blocks, and the hand mirror's use in hooks/src/glue/items/use_items.rs:290-371. Also run make contract-check and make agent-gate when no other agent is building. Java: TileJarBrain, TileJar, TileJarFillable, BlockJar, BlockCandle, BlockCosmeticSolid, BlockNitor, TileNitor, TileArcaneBore, TileArcaneBoreBase, ContainerArcaneBore, GuiArcaneBore, BlockWoodenDevice and BlockWoodenDeviceItem; pass DIR=assets/decompiled/Thaumcraft to make java-show.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
