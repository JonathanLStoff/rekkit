# Thermal Rustpansion fluids: what the hooks must do

Read from ThermalFoundation 1.2.6 by the fluids worker (2026-12-26); `gen_fluids.py` writes everything the JSON can say. All effects hang on the config flag `effect` (default true). "Every 8 ticks" is server side.

Declare in the hooks: redstone, glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, mana, steam, coal.

| fluid | effect |
|---|---|
| pyrotheum | a creeper that enters blows up (power 6) and is gone; fire source, flammable to the sides; its random tick converts neighbours (`BlockFluidPyrotheum#preInit` 40-51), else lights flammable neighbours or puts fire on solid ground under air |
| cryotheum | puts out burning entities; speed capped at 0.05; every 8 ticks: zombie or creeper becomes a snow golem, blizz or snow golem gets two potions of 120 ticks, blaze takes 10 damage, others 2 |
| redstone | weak power 2 * level + 1 |
| glowstone | a falling living entity's fall speed is halved, fall distance capped at 20; every 8 ticks two potions of 120 ticks |
| ender | every 8 ticks: teleport to a random spot in x +-8, y 0 to 7, z +-8, if it is not solid |
| mana | weak power 15; every 4 ticks a 1 in 100 chance of the same teleport |
| aerotheum | sideways speed capped at 0.1, falling halved; projectiles' x and z scaled by a gaussian * 1.5; every 8 ticks two potions |
| petrotheum | every 8 ticks three potions of 600 ticks; converts stone-like blocks (`BlockFluidPetrotheum#preInit` 41-44) |
| coal | fire source, flammable |
| steam | none |

UNSURE: the potions' names (obfuscated in the Java); coal's spread values; flow speed and drop-off (engine defaults used).
