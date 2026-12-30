---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:base-electric
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-registry-ic2']
---

# rustbm: Base: joule stores and item charge over EuStorage

Pure joule rules in src/electric.rs: a store with capacity, clamp to [0, max], voltage (120 V default), per-tick intake of watts as joules, the request (room left), over-voltage explosion (power 1.5, smoking, blocks broken) when voltage sensitive, the wattBuffer of two ticks, disabled ticks (set, not added, not saved). Item side in glue/electric.rs over rekkit_core::energy::EuStorage and rekkit_hooks::eu: capacity and transfer in joules converted by IC2_RATIO 40.0 J per EU; the charge bar is durability 100 - percent; the tooltip colours (dark red at or below a third, dark green above two thirds, gold otherwise) and the creative pair (uncharged, full). Keep the onCreated no-op. Done: make contract-check clean for the stores it names; their level 3 and 5 scenarios pass (joules saved as "joules" in NBT; item tag "electricity"). Read further only if the spec leaves a doubt: TileEntityElectricityRunnable#g, TileEntityElectricityRunnable#onReceive, TileEntityDisableable#g, ItemElectric#setJoules, ItemElectric#getJoules, ItemElectric#onReceive, ItemElectric#a.

Size: ~120k tokens.
Read first: spec Base: TileEntityDisableable (disabled ticks, not saved), Base: TileEntityElectricityReceiver (voltage, unregister), Base: TileEntityElectricityRunnable (receive into a wattBuffer), Base: TileEntityElectricityStorage (joules store), Base: ItemElectric (charge bar, tooltip, creative stacks)
Java: TileEntityElectricityStorage#onReceive, TileEntityElectricityStorage#getRequest, TileEntityElectricityStorage#setJoules
Files: mods/icbm/src/electric.rs, mods/icbm/hooks/src/glue/electric.rs
