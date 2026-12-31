---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: independent review 3 of 4: machines, xp, enchant, luggage

## Description

## Comments

### 2026-12-31T06:10:27Z · @parity-critic

[parity-critic] done: machines, xp, enchant, luggage reviewed against the Java: 1 major (full luggage's item search is slow, time estimated), 3 minor; nothing found that doubles items or loses a luggage's contents.
machines: 0 findings. Compared TileEntityVacuumHopper, BlockVacuumHopper, TileEntityXPBottler, WorkerLogic, TileEntityAutoAnvil, VanillaAnvilLogic, TileEntityAutoEnchantmentTable, TileEntitySprinkler, ItemDistribution, GenericTank, SidedFluidHandler, EnchantmentUtils, LiquidXpUtils; the sizes, slots, gauges and tabs of GuiAutoAnvil, GuiXPBottler, GuiVacuumHopper, GuiSprinkler, GuiAutoEnchantmentTable and their containers; Block classes of the four machines (shape, material, rotation).
xp: 1 minor. Compared TileEntityTank, BlockTank, ItemTankBlock, BucketFillHandler, TileEntityXPDrain, TileEntityXPShower, EntityXPOrbNoFly, OpenBlock (215-470), BlockTankRenderer, TileEntityTankRenderer.
enchant: 0 findings. Compared the three Enchantment classes, their three handlers, FlimFlamRegistry, FlimFlamDescriptionSimple, all 17 flim flams, CommandFlimFlam, CommandLuck, ServerTickHandler.
luggage: 1 major (estimate, to measure), 2 minor. Compared EntityLuggage, ItemLuggage, EntityAICollectItem, ContainerLuggage, GuiLuggage, LuggageDropHandler, GenericInventory's load and save. Nothing found that doubles or loses its contents.
Settled by reading: event.dimension.key().to_string() (xp/tank.rs and others) is the plain id, so neighbours do wake a tank.
Not compared: the Java renderers of anvil, enchanting table, hopper, sprinkler, shower and luggage; TankRenderUtils (the wave and corner heights); xpshower_render; the library's side selector and trackball (ours read, theirs not).
Unsure, no follow_up: 1.7.10 Forge may count a water bottle as a container of 1000 mB, so that a right click with one filled a tank; ours does nothing. From memory only.
Nothing was built or played.

## Resolution

### 2026-12-31T06:10:27Z · @conductor

machines, xp, enchant, luggage reviewed against the Java: 1 major (full luggage's item search is slow, time estimated), 3 minor; nothing found that doubles items or loses a luggage's contents.
