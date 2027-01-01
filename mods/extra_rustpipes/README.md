# Extra RustPipes (`extra_rustpipes`)

Based on [Additional Pipes](https://github.com/tcooc/AdditionalPipesBC) by Zeldo, DaStormBringer and tcooc.

Eight more pipes for BuildRust and a chunk loader, for Minecraft 26.4.1 on Horizon. It needs `buildrust`. The
behaviour outline is `planning/mods/extra_rustpipes.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

## What it adds

- **Item Teleport Pipe**, **Waterproof Teleport Pipe**, **Power Teleport Pipe**: send items, liquid or MJ to another
  teleport pipe of the same kind, over any distance in the same dimension.
- **Distribution Transport Pipe**: sends items out one side at a time. Its screen sets how many stacks each side gets;
  BuildRust's wrench opens the next side.
- **Advanced Wooden Transport Pipe**: pulls items out of an inventory, 1 MJ an item, through a filter of nine items
  that are either required or excluded. The wrench turns it to the next inventory.
- **Advanced Insertion Pipe**: puts items into the inventories beside it before it passes them on.
- **Redstone Transport Pipe**: gives a redstone signal while an item is inside.
- **Waterproof Redstone Pipe**: gives a redstone signal while its middle is full.
- **Teleport Tether**: keeps the 3x3 chunks around it loaded for as long as it stands, with no fuel. F9 shows or hides
  the borders of the loaded chunks.

## Using the teleport pipes

1. Place one teleport pipe at each end. Each needs a BuildRust pipe of its own transport beside it (transport,
   waterproof or conductive): a teleport pipe never joins a chest, tank or machine directly.
2. Right-click each pipe without a pipe or wrench in hand and set the same frequency on both with the -100 to +100
   buttons.
3. Press **Switch** on the receiving pipe until it reads "Can Receive: true". What is sent comes out in a pipe beside
   the receiver. With several receivers, items and liquid go to one at random and MJ is split evenly.

The first player to right-click a teleport pipe owns it for good. In multiplayer, pipes link only to pipes of the same
owner. A pipe in an unloaded chunk receives nothing: a Teleport Tether keeps it loaded.

With no receiver, items go back the way they came, and liquid is not taken. A broken teleport pipe forgets its
frequency.

## Settings

None. The original's config file is not read; the mod plays by its defaults.

## Good to know

- MJ sent to a receiver with several pipes beside it is split between them. The original gave each pipe the whole share.
- The nine filter slots of the Advanced Wooden Transport Pipe hold pictures of items, so no item is used up or lost.
- The Distribution Transport Pipe skips a side with a wooden pipe. The original stopped there.
- The Waterproof Redstone Pipe's signal is steady. The original's flickered below a full middle.
- The original's optional recipes that turn waterproof and power pipes back into transport pipes are not included.

## Licence

The upstream mod names no author or licence and is treated as All Rights Reserved: this is an independent
implementation of its gameplay behaviour under the MIT licence, with no upstream code and with all art drawn new.
