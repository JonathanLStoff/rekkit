# Advanced Rustchines (`advanced_rustchines`)

Three machines for InrustrialCraft 2 that speed up while they work, for Minecraft 26.4.1 on Horizon. It needs
`inrustrialcraft_2`. The behaviour outline is `planning/mods/advanced_rustchines.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

## What it adds

- **Rotary Macerator**: does InrustrialCraft 2's macerator recipes. A supplement can change the result.
- **Singularity Compressor**: does InrustrialCraft 2's compressor recipes.
- **Centrifuge Extractor**: does InrustrialCraft 2's extractor recipes. It has three output slots.
- **Refined Iron Dust**: smelts into InrustrialCraft 2 refined iron.

Each machine is crafted from an Advanced Machine Block, the matching InrustrialCraft 2 machine and seven of refined iron
(Rotary Macerator), obsidian (Singularity Compressor) or electrolyzed water cells (Centrifuge Extractor).

## Using the machines

1. Supply EU. A machine takes up to 32 EU a packet and holds 5031 EU. A bigger packet blows it up. The compressor and
   extractor also take charge from the slot under the input: electric items, redstone dust (a full buffer) or a single
   use battery (1000 EU). That slot does nothing in the Rotary Macerator.
2. Put the input in. The machine starts slow and speeds up to 7500 while it has work, and slows down when it has none.
   From cold the first operation takes about 500 ticks; at top speed one takes 16 ticks and 48 EU.
3. A redstone signal keeps the machine at speed with nothing to do, for 3 EU a tick.

Four upgrade slots take InrustrialCraft 2 upgrades:

- **Overclocker**, up to 32: raises the top speed by 500 and makes the machine speed up faster. Speeding up costs twice
  as much EU for each one.
- **Transformer**, up to 10: multiplies the largest packet by four for each one.
- **Energy storage**: adds 5000 EU to the buffer for each one.

The slot beside the Rotary Macerator's input holds a supplement:

| Macerator result | Supplement | New result | Operations per supplement |
|---|---|---|---|
| iron dust | coal or charcoal | refined iron dust | 128 |
| copper dust | tin ingot, tin ore or anything else that macerates to tin dust | bronze dust | 4 |
| coal dust | water cell | one hydrated coal dust | 8 |

Clicking the supplement slot while operations are left uses up one supplement. While they are left, an input that the
supplement does not fit is not processed.

An InrustrialCraft 2 wrench turns a machine to the side clicked, or takes it away whole. Mined with a pickaxe, a machine
drops an Advanced Machine Block instead.

## Settings

`advanced_rustchines.toml` sets the sound events of the machines. `"null"` is no sound.

- `advMaceratorSound`, `advCompressorSound`, `advExtractorSound`: the loop of each machine while it works.
- `interuptSound`: played once when an interrupted machine has spun down.

## Differences from the original

- The supplement count is saved. The original started it full again after every chunk unload.
- A recipe that needs several items takes all of them. The original took one.
- With many overclockers the speed stops at the top speed. The original's ran over and turned negative.
- Taking the supplement out before its count runs out does not crash the game.
- A removed machine drops everything in it. The original dropped only the first stack.

## Licence

The upstream mod names no author or licence and is treated as All Rights Reserved: this is an independent
implementation of its gameplay behaviour under the MIT licence, with no upstream code and with all art drawn new.
