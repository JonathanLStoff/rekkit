# thermal_foundation recipes

Source: `TFItems.postInit` (ThermalFoundation 1.2.6-118, lines 231-324), `ItemHelper` helpers in CoFHCore 3.1.4-329, `FurnaceFuelHandler` call in `TFItems` (line 196), `TFProps.dustPyrotheumFuel = 24000`.

Vanilla field settlement (by use in both archives):
- `Items.field_151045_i` = diamond (BloodMagic altar and potion uses; Forestry uses).
- `Items.field_151122_aG` = book (Forestry catalogue and worktable uses).
- `Items.field_151065_br` = blaze powder (BloodMagic, Forestry factory uses).
- `Items.field_151126_ay` = snowball (Forestry and BloodMagic uses).
- `Items.field_151119_aD` = clay ball (Forestry crate registry names it "cratedClay").

Ore-dictionary names are written as c: tags. `sand` is the vanilla sand block item (minecraft:sand). `bucketRedstone`, `bucketGlowstone`, `bucketEnder` are Thermal fluid buckets (c:buckets/...).

## Shaped

| Result | Count | Pattern | Ingredients |
|---|---|---|---|
| lexicon (TFItems.lexicon) | 1 | ` D ` / `GBI` / ` R ` | D diamond, G c:ingots/gold, B book, I c:ingots/iron, R c:dusts/redstone |

## Shapeless

| Result | Count | Ingredients |
|---|---|---|
| pyrotheum dust | 2 | c:dusts/coal, c:dusts/sulfur, c:dusts/redstone, blaze powder |
| cryotheum dust | 2 | snowball, c:dusts/saltpeter, c:dusts/redstone, c:dusts/blizz |
| aerotheum dust | 2 | sand, c:dusts/saltpeter, c:dusts/redstone, c:dusts/blitz |
| petrotheum dust | 2 | clay ball, c:dusts/obsidian, c:dusts/redstone, c:dusts/basalz |
| blizz dust | 2 | c:rods/blizz |
| blitz dust | 2 | c:rods/blitz |
| basalz dust | 2 | c:rods/basalz |
| electrum dust | 2 | c:dusts/gold, c:dusts/silver |
| invar dust | 3 | c:dusts/iron, c:dusts/iron, c:dusts/nickel |
| bronze dust | 4 | c:dusts/copper x3, c:dusts/tin |
| signalum dust | 4 | c:dusts/copper x3, c:dusts/silver, c:buckets/redstone |
| lumium dust | 4 | c:dusts/tin x3, c:dusts/silver, c:buckets/glowstone |
| enderium dust | 4 | c:dusts/tin x2, c:dusts/silver, c:dusts/platinum, c:buckets/ender |

Two-way storage (ingot and nugget, shapeless), for iron, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium:
- c:ingots/<metal> (1) gives 9 c:nuggets/<metal>.
- 9 c:nuggets/<metal> give 1 c:ingots/<metal>.

Reverse storage (block to ingots, shapeless), for copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium:
- c:blocks/<metal> (1) gives 9 c:ingots/<metal>.

Gears, shaped (3x3, result 1 gear). Pattern ` X ` / `XIX` / ` X ` with X = c:ingots/<metal> and I = c:ingots/iron. Applies to iron, gold, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium.
- Crafter slot layout used by the scenarios: X in slots 1, 3, 5, 7; I in slot 4.

## Smelting (furnace, 0.0 xp)

| Input | Output |
|---|---|
| dust iron | iron ingot (vanilla) |
| dust gold | gold ingot (vanilla) |
| dust copper | copper ingot |
| dust tin | tin ingot |
| dust silver | silver ingot |
| dust lead | lead ingot |
| dust nickel | nickel ingot |
| dust platinum | platinum ingot |
| dust mithril | mithril ingot |
| dust electrum | electrum ingot |
| dust invar | invar ingot |
| dust bronze | bronze ingot |
| dust signalum | signalum ingot |
| dust lumium | lumium ingot |

Enderium dust has no smelting recipe.

## Fuel

- Pyrotheum dust is furnace fuel: 24000 ticks (`FurnaceFuelHandler.registerFuel(dustPyrotheum, 24000)`).

## Dye

- coal dust and charcoal dust are registered as dyeBlack; sulfur dust as dyeYellow (OreDictionary, no recipe).
