---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: in-progress
priority: high
epic: rekkit-core-3
labels:
- core
- compat
- for:buildrust
- for:rustpower_2
- for:inrustrialcraft_2
- for:equivalent_rust_2
---

# Cross-mod item and fluid transport via rekkit_hooks::conduit (BC pipes <-> RP2 tubes <-> IC2/EE2)

## Description

Implement rekkit_hooks::conduit::ItemConduit and FluidConduit across BuildRust item/waterproof pipes, RustPower 2 pneumatic/fluid tubes, IC2 machines/cells, and EE2 Alchemical Chest / Energy Condenser so pipes and tubes connect and transfer items/fluids seamlessly across all four mods using rekkit_hooks::conduit::neighbor_mask.

## Comments

### 2026-12-25T19:34:23Z · @conductor

Decided by the user 2026-12-25: item pipes connect to any inventory; easier, not cheaty.

What compatibility means here:
- Items: a pipe or tube of any mod joins every block with an inventory on that face, vanilla or modded, through the engine's item capability. No tag of allowed blocks. A machine's own side rules still hold (a furnace gives and takes only what that side allows), and RedPower keeps its own closed sides.
- Pipes of different mods join each other and pass whole stacks with all their data (rekkit_hooks::conduit::ItemConduit). A stack crosses at the receiving pipe's normal entry speed; paint and pipe colour do not cross.
- Pulling out still costs what it costs in each mod: a wooden pipe needs MJ, a RedPower filter or transposer needs its pulse. No free extraction, no conversion between MJ, EU and blutricity.
- Fluids: tanks join through the engine's fluid capability, same rule.

State:
- Done in code, not yet proven in game: BuildRust item pipes and RedPower tubes joining each other and any inventory.
- Open: fluid pipes between BuildRust and RedPower (FluidConduit), quarry / mining well / pump output into RedPower tubes, RedPower movers output straight into a BuildRust pipe, EE2 chests and condenser checked against both.

### 2026-12-25T20:10:55Z · @conductor

Proven live 2026-12-25 with both mods in one game (before package_hooks.py gave each mod's shared crates their own names, two of our mods could not be built into one game): an enchanted sword ejector -> tube -> cobblestone pipe -> tube -> chest; ejector -> gold pipe -> tube -> chest; mining well -> tube -> chest; a tube joins the auto workbench, a chest and a dispenser and lets go when they are removed. Being written: fluids (RedPower pipe offers and uses the engine's FLUIDS). Open: a tube does not show a join to a mining well or quarry although it takes their output; EE2 chests and condenser, IC2 machines.

### 2026-12-25T20:28:52Z · @conductor

Fluids proven live 2026-12-25: RedPower pump -> RedPower pipe -> BuildRust tank (1000 of 1000 mB); -> BuildRust liquid pipes -> tank (1000 of 1000); tank -> RedPower pipe, pump, pipe -> tank (3000 of 3000). At most 100 mB a tick across the border. RedPower's pipe offers and uses the engine's FLUIDS, BuildRust's liquid pipes offer it for filling only; the FluidConduit trait is unused and can go. Open: tube shows no join to a mining well or quarry; EE2 chests and condenser, IC2 machines.
