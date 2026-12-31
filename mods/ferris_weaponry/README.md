# Ferris Weaponry (`ferris_weaponry`)

Hand weapons, thrown weapons, guns, dynamite, a cannon and a training dummy, for Minecraft 26.4.1 on Horizon. It needs
no other mod. The behaviour outline is `planning/mods/ferris_weaponry.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

## What it adds

Spears, halberds, battleaxes, warhammers, knives and flails each come in wood, stone, iron, diamond and gold.

- **Wooden Spear**, **Stone Spear**, **Iron Spear**, **Diamond Spear**, **Golden Spear**: melee weapons that can also be
  thrown.
- **Wooden Halberd** to **Golden Halberd**: right-click switches stab mode, with more damage and less knockback.
- **Wooden Battleaxe** to **Golden Battleaxe**: heavy axes, twice as fast on logs as on other blocks they mine.
- **Wooden Warhammer** to **Golden Warhammer**: hold right-click for a smash that hurts what is around you.
- **Wooden Knife** to **Golden Knife**: short blades that can also be thrown, and cut cobwebs for string.
- **Wooden Flail** to **Golden Flail**: right-click throws a chained ball that swings back.
- **Javelin**: hold right-click to draw, let go to throw. It stacks to 16.
- **Musket**, **Musket with Bayonet**, **Musket Round**: a gun, also with a blade that stabs like an iron knife.
- **Blunderbuss**, **Blunderbuss Shot**: a gun that fires ten pellets and does less damage the further they fly.
- **Musket Barrel**, **Blunderbuss Barrel**, **Stock**: gun parts.
- **Crossbow**, **Crossbow Bolt**: loaded first, then aimed and fired.
- **Blowgun**, **Poisonous Dart**: the dart poisons and slows its target for 8 seconds.
- **Dynamite**: lit in the hand, then thrown.
- **Fire Rod**: sets what it hits on fire for 12 to 14 seconds. It lasts one hit.
- **Cannon**, **Cannon Ball**: a cannon you ride, aim and fire. The ball leaves a crater.
- **Training Dummy**: a target that rocks when hit. Attacks do not wear it down.

## Using the weapons

**Guns, crossbow and blowgun**

1. Hold right-click to reload. You need the ammunition in your inventory, except in creative.
2. Let go once it is loaded.
3. Hold right-click to aim and let go to fire. The round is used when the weapon fires.

**Cannon**

1. Place it, then right-click it with a Cannon Ball to load. This takes 1 ball and 1 gunpowder and lasts 5 seconds.
2. Right-click it to get on, and right-click again to get off.
3. Aim by looking, and press jump to fire.

**Dynamite**: right-click to light it, then right-click again to throw it. A lit stick never explodes in your hand: it
goes out. Water puts out a thrown one.

**Warhammer**: hold right-click for at least 25 ticks, then let go. You cannot raise a warhammer again for 30 seconds.

**Dispensers** fire Musket Rounds, Javelins, Crossbow Bolts, Poisonous Darts, Dynamite and Blunderbuss Shot. They fire a
Cannon Ball when they also hold gunpowder.

**A note on spears:** the five spears use the same recipe grid as vanilla's spears, and the mod's spears win. With the
mod on, vanilla's wooden, iron, golden and diamond spears cannot be crafted. Vanilla's stone spear can only be made from
blackstone or cobbled deepslate.

## Settings

`ferris_weaponry-common.toml`, in the `[weaponmod]` table. Every value is `true` or `false`. A weapon family that is
off has no recipes, no place in the creative tab and no use.

| Key | Default | Meaning |
|---|---|---|
| `spear` | `true` | Spears |
| `halberd` | `true` | Halberds |
| `battleaxe` | `true` | Battleaxes |
| `warhammer` | `true` | Warhammers |
| `knife` | `true` | Knives. The bayonet musket needs this and `musket`. |
| `flail` | `true` | Flails |
| `javelin` | `true` | Javelin |
| `musket` | `true` | Musket, rounds and barrel. The Stock needs this or `blunderbuss`. |
| `crossbow` | `true` | Crossbow and bolts |
| `blowgun` | `true` | Blowgun and darts |
| `dynamite` | `true` | Dynamite |
| `firerod` | `true` | Fire Rod |
| `cannon` | `true` | Cannon and cannon balls |
| `blunderbuss` | `true` | Blunderbuss, shot and barrel |
| `dummy` | `true` | Training Dummy |
| `cannon-block-damage` | `true` | Cannon balls break blocks |
| `dynamite-block-damage` | `true` | Dynamite breaks blocks |
| `can-throw-knife` | `true` | Right-click throws a knife. Off, it blocks. |
| `can-throw-spear` | `true` | Right-click throws a spear. Off, it blocks. |

## Differences from the original

- Dynamite thrown in creative uses no stick.
- A second stack of dynamite lit while one is burning has its own fuse.
- A short tap with a blowgun keeps the dart.
- The warhammer's 30 second rest is kept when you leave and rejoin, and after death.
- A loaded gun stays loaded when you choose another slot.
- Recipes also accept a worn musket, iron knife or flint and steel.
- Dispensers fire in all six directions, including up and down.
- A cannon that breaks while loading or loaded always gives back its ball and gunpowder.

## Licence

The upstream mod is by Balkon and names no licence. It is treated as All Rights Reserved: this is an independent
implementation of its gameplay behaviour under the MIT licence, with no upstream code and with all art drawn new.
