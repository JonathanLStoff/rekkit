# Blood Rust (`blood_rust`)

Blood altars, a soul network, rituals, spells and demons for Minecraft 26.4.1 on Horizon. The behaviour outline is
`planning/mods/blood_rust.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

## What it adds

- **Blood Altar**: holds life essence (LP), taken from players and mobs, and turns items into slates, orbs and crystals.
  Runes around it raise its tier, speed and capacity.
- **Blood Orbs** and the **soul network**: an orb binds to its owner and moves LP between the altar and the owner's
  network, which pays for sigils, rituals and spells.
- **Sigils**: held tools that spend LP, from the Water and Lava Sigils to the Sigil of the Phantom Bridge.
- **Rituals**: patterns of Ritual Stones around a Master Ritual Stone, started with an activation crystal. The Ritual
  Diviner places the stones.
- **Spells**: the Spell Table casts one simple spell; a chain of spell blocks builds a Complex Spell Crystal.
- **Alchemy**: the Alchemic Chemistry Set, the Alchemic Calcinator, reagents in belljars and routers, and potion flasks.
- **Teleposers**: swap the blocks of two areas and the creatures in them.
- **Armour**: Bound Armour, and omega armour for each of the four elements.
- **Demons**: summoned demons, elementals, meteors and the demon village.

LP is its own unit: it never converts to EU, RF or MJ. Life essence is also a fluid, 1 mB to 1 LP, so other mods' pipes
can move it.

## Differences from the original

- The soul network belongs to the player's UUID, not the name: a renamed player keeps the LP.
- Large area effects are spread over several ticks.

## Licence

The mod's code is under the MIT licence, written from the original's behaviour, with all textures drawn new. The original is
Blood Magic: Alchemical Wizardry 1.3.3-17 by WayofTime, https://github.com/WayofTime/BloodMagic, under the Creative
Commons Attribution 4.0 International License, https://creativecommons.org/licenses/by/4.0/. The demon village's building
schematics are the original's under that licence: see `VILLAGE_BUILDING_LICENSE.txt`.
