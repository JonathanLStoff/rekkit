# How these notes are written

Facts from Thermal Rustpansion's Java (`assets/decompiled/thermalexpansion`, Minecraft 1.4.7, and `assets/decompiled/ThermalExpansion-[1.7.10]4.1.5-248`; the newer wins where both have a feature), for people who will write their own Rust without reading the Java again.

- Every fact carries its place: `Class#method`. What you did not read, mark `UNSURE`. Never fill a gap from memory or a wiki.
- Exact numbers: ticks, capacities, speeds, heat, chances, slot indexes and pixel positions, texture file and sprite index per face, recipe shapes, default config values.
- Say what a player sees and what redstone, hoppers and pipes can do with each block.
- Do not paste Java; short formulas are fine. Tables over prose.
- Read a class's outline first (`python scripts/java_outline.py show assets/decompiled/thermalexpansion "Class#method"`), then its methods. At most 200 lines at a time. No sweeps.
- Minecraft names are obfuscated: name the vanilla thing, not the letter code.
- Write after each class group, not at the end. If you run out of turns, end the file with `## Not read yet` and the class names.
