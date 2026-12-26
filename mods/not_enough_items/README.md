# Not Enough Items (`not_enough_items`) for Horizon

A port of ChickenBones' Not Enough Items to Rust, on Minecraft 26.4.1 and the Horizon engine. It adds no blocks or items of its own: everything is drawn over the container screen that is open.

## What it does

- **Item panel:** every item beside the open screen, with pages, a search box and item groups. In cheat mode a left click gives a stack and a right click gives one.
- **Recipes:** R shows how an item is made, U what it is used for. "?" lays the recipe out in the crafting grid.
- **Cheat buttons:** delete, game mode, rain, magnet, four times of day, heal, and seven saved inventories.
- **Enchantment window (X):** puts any enchantment on the held item.
- **Slots:** the mouse wheel moves single items; Q and a click drops a stack.
- **Overlays:** F7 marks where monsters can spawn, F9 shows chunk borders.
- **Options:** the button at the bottom left; saved in `not_enough_items.json`.

## Differences from the original

- The item groups are the game's creative tabs.
- The options window has two settings: NEI on or off, and the mode.
- There are no fireworks recipes and no separate creative inventory.
- The spawn overlay uses today's rule for monsters: no light from blocks, instead of less than 8.

## Layout

- `src/`: the rules, without the engine.
- `hooks/`: what connects them to the game.
- `content/`: the mod's data for the engine.
