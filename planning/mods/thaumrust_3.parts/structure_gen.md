### Wizard tower structure

`ComponentWizardTower`, a village piece added by `VillageManager#getVillagePieceWeight`: weight 15, at most 0 to 1 per village (one more in a large one: `random(0 + size, 1 + size)`). It sits at the average ground level. In the port the tower joins the vanilla village house pools through a pool file with `horizon:add_to` (Lithostitched's `add_template_pool_elements`; horizon/docs/modding/src/how-to/content-mods.md:1317-1330). Local coordinates (x, y, z), before the village turns it:

- Shell 1..5 by 1..5, y 0-11, without its corner columns: cobblestone walls, air inside, plank floors at y 0, 5 and 10. Below y -1 cobblestone fills down to the ground; above y 12 is cleared.
- Chiseled stone bricks on the four corners (1 and 5) at y 0, 5 and 10.
- Glass panes at (3, 7-8, 1), (3, 7-8, 5) and (3, 2-3, 5). Glowstone at (3, 5, 3), in the middle floor.
- Ladder on x 4, z 3, y 1-9, with a trapdoor over it at y 10.
- Door at (3, 1-2, 1); a cobblestone stair at (3, 0, 0) when that is air over a solid block.
- Chest at (2, 6, 2) on the upper floor, with the tower's own loot table, 4 to 9 stacks: `ComponentWizardTower:10-20`.
- One wizard villager is spawned with the piece, at local (7, 1, 1).

Not read here, so take them from the Java: the loot entries, the piece's bounding box, and `b(int)`, the villager's profession.

**Corrected from the Java (2026-12-27, fourth round):** Kept as the original: the cobblestone foundation and the clearing cover x 0 to 4, z 0 to 11, so none goes under the wall at x 5 (ComponentWizardTower:91-96).

### Wizard villager trades

`Thaumcraft#load` registers villager type `Config.entWizardId` with the skin `/thaumcraft/resources/wizard.png`, and `VillageManager` as its trade handler (`manipulateTradesForVillager`). The offers, give then get:

| Gives | Gets |
|---|---|
| 1 emerald | 1 knowledge fragment |
| 4-6 quicksilver | 1 emerald |
| 1 emerald | 1 alumentum |
| 4-6 amber | 1 emerald |
| 1 emerald | 1 Nitor (`Config.itemResource` meta 1) |
| 24-31 chicken nuggets | 1 emerald (listed twice, so twice as likely) |
| 2-3 bookshelves | 1 knowledge fragment |
| 1 emerald | 2-3 shards of one kind, air, fire, water, earth or vis |
| 1 Wand of the Adept | 2-3 knowledge fragments |

The amounts are rolled once per villager and kept. The 1.4.7 villager shuffles the list, starts with one offer and gains more as he trades: that part is vanilla's code, not in this archive. He has no work block, so in the current game the port must keep his profession from being reset (a villager with no job site, level 1 and no experience loses it).

### Wizard villager look

The vanilla villager body with `thaumcraft/resources/wizard.png` as its whole skin; the mod has no model or renderer of its own for him. The current game draws a villager as a biome skin with a profession layer on top, so the port's profession layer must be opaque wherever the original skin is, or the biome's robe shows through.
