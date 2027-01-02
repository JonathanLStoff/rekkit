# How these notes are written

Facts from RustyRails's Java (`assets/decompiled/rustyrails/rustyrails/`, Minecraft 1.4.7), for people who will write their own Rust without reading the Java again.

- Every fact carries its place: `Class#method`. What you did not read, mark `UNSURE`. Never fill a gap from memory or a wiki.
- Exact numbers: ticks, capacities, speeds, heat, chances, slot indexes and pixel positions, texture file and sprite index per face, recipe shapes, default config values.
- Say what a player sees and what redstone, hoppers and pipes can do with each block.
- Do not paste Java; short formulas are fine. Tables over prose.
- Read a class's outline first (`python scripts/java_outline.py show assets/decompiled/rustyrails/rustyrails "Class#method"`), then its methods. At most 200 lines at a time. No sweeps.
- Minecraft names are obfuscated (`ur` ItemStack, `up` Item, `amq` Block, `any` TileEntity, `yc` World, `py` EntityMinecart): name the vanilla thing, not the letter code.
- Write after each class group, not at the end. If you run out of turns, end the file with `## Not read yet` and the class names.
