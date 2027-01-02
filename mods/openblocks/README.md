# OpenBlocks (`openblocks`)

A port of OpenBlocks 1.6 for Minecraft 1.7.10 to the Horizon engine (26.4.1). The original is the version in the Agrarian Skies 2 pack. Decompiled code of the original was read to write the behavior specs for this port.

## What you get

- Get around: elevators, rope ladders, hang gliders and fans that push.
- Build: guides that show a shape in the air, a crane on your back that lifts blocks, imaginary blocks, canvases, paint and stencils.
- Automate: vacuum hoppers, block breakers and placers, item droppers, cannons that throw items, sprinklers, an automatic anvil and enchanting table.
- Store: tanks for every fluid, liquid experience with drains, showers and bottlers, and a luggage that follows you.
- Explore: a cartographer that draws height maps, a projector to show them, sleeping bags and golden eyes.
- Play: graves that keep your things, trophies, bear traps, a golden egg, sonic glasses and an enchantment full of pranks.

## Layout

- `Cargo.toml`, `src/`: pure Rust rules, with shared code from `rekkit_core`.
- `tests/`: tests for those rules.
- `hooks/`: `mod_api::Hooks` implementation for Horizon (namespace `openblocks:`).
- `content/`: content manifest (`horizon-mod.toml`), assets and data, no code.
- `asset-map.json`, `horizon-registry.toml`: texture mapping and registry page metadata.

## Check

- `make check-mods MOD=openblocks`
- `cargo test -q --manifest-path mods/openblocks/Cargo.toml`

## Credits

OpenBlocks was made by Mikee, NeverCast, boq and Lyqyd (OpenMods Team).

- OpenBlocks: https://github.com/OpenMods/OpenBlocks
- OpenModsLib: https://github.com/OpenMods/OpenModsLib

Both are under the MIT licence. The textures, sounds and texts in this mod come from the originals. See `LICENSE.txt` for the full licence texts and `NOTICE` for what comes from each.
