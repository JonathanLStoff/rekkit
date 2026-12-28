# Oxidized Pressure Plates (`oxidized_pressure_plates`) for Horizon

A port of Myrathi's Obsidian Pressure Plates (`ObsidiPlates` 3.0.0.18, Minecraft 1.7.10) to Rust, on Minecraft 26.4.1 and the Horizon engine. It adds pressure plates that answer only to players or only to mobs.

## What it does

There are 8 plates, `[shrouded_][silent_]{obsidian,mossy}_pressure_plate`, in the vanilla Redstone tab.

- **Obsidian:** only players press it.
- **Mossy:** only mobs press it. Players, dropped items and bats do not.
- **Silent:** makes no click.
- **Shrouded:** drawn almost see-through.
- **Signal:** 15 on every side while pressed, and strong power only into the block below. A plate lets go about a second after the last one steps off.
- **Support:** a plate stands on a solid top or a fence, and drops as an item when that goes.
- **Recipes:** 8 shaped recipes make the plates. 6 smelting recipes turn silent and shrouded plates back into plain ones.

## Differences from the original

- The strength of the shroud is fixed. The original's `shroudAlpha` setting is not ported.
- Plates also stand on glass, by today's rule for support. The original refused it.

As in the original, the obsidian and the mossy plate have the same display name.

## Layout

- `src/`: the rules, without the engine.
- `hooks/`: what connects them to the game.
- `content/`: the mod's data for the engine.
- `tests/`: the tests, and the scenarios for the live game in `e2e_actions.json`.

## How to test it

```bash
cargo test --manifest-path mods/oxidized_pressure_plates/Cargo.toml
make hooks-cargo MOD=oxidized_pressure_plates CMD="test"
make check-mods MOD=oxidized_pressure_plates
make e2e-mod MOD=oxidized_pressure_plates
make play MOD=oxidized_pressure_plates
```

`make e2e-mod` runs the scenarios in the game. `make play` opens a world with the mod to try by hand.

## Credits and licence

The original is by Myrathi, who credits JadedCat. Its licence is Creative Commons BY-NC-ND 3.0 Unported. This port is our own code and contains no file of the original, which had no textures of its own. No Minecraft art is shipped either. The plates use the game's own block textures, and the six see-through ones for the shrouded plates are made from them when the game loads. If a resource pack changes those textures, the plates change with it.
