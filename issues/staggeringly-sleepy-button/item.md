---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract scenario for Haste's air speed (enchantments.json)

{"name": "enchantments: Haste I, II and III add 0.495, 0.99 and 1.485 air speed while worn, not in the hand", "level": 2, "covers": ["Haste boots raise air speed by 0.495 of the game's per level"], "java": "EventHandler#livingTick:246-248 (0.02 + level * 0.015 * 0.66)", "area": [7, 7], "steps": [{"command": "gamemode survival @s"}, {"equip": "minecraft:iron_boots", "slot": "feet"}, {"wait": 5}, {"attribute": "thaumrust_3:air_speed", "save": "plain"}, {"expect_value": "abs($plain - 1) < 0.0005"}, {"equip": "minecraft:iron_boots[enchantments={\"thaumrust_3:haste\":1}]", "slot": "feet"}, {"wait": 5}, {"attribute": "thaumrust_3:air_speed", "save": "h1"}, {"expect_value": "abs($h1 - $plain - 0.495) < 0.0005"}, {"equip": "minecraft:iron_boots[enchantments={\"thaumrust_3:haste\":2}]", "slot": "feet"}, {"wait": 5}, {"attribute": "thaumrust_3:air_speed", "save": "h2"}, {"expect_value": "abs($h2 - $plain - 0.99) < 0.0005"}, {"equip": "minecraft:iron_boots[enchantments={\"thaumrust_3:haste\":3}]", "slot": "feet"}, {"wait": 5}, {"attribute": "thaumrust_3:air_speed", "save": "h3"}, {"expect_value": "abs($h3 - $plain - 1.485) < 0.0005"}, {"command": "item replace entity @s armor.feet with air"}, {"hold": "minecraft:iron_boots[enchantments={\"thaumrust_3:haste\":3}]"}, {"wait": 5}, {"attribute": "thaumrust_3:air_speed", "save": "held"}, {"expect_value": "abs($held - $plain) < 0.0005"}], "for": ["enchantments"]}

## Resolution

### 2026-12-28T22:19:09Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
