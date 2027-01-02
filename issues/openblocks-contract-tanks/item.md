---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract: the tank's name and tooltip scenarios ask the inventory command, which gives neither

Three scenarios (one in tank.json, two in tank_item.json) fail although the game is right. What they expect is unchanged, only how they get there. The photo strip was measured on real pictures: 0 pixels differ when the second line is missing (xpE), 3920 when it is there (xpL). The steps ran in xpL with a wider strip; this narrower one has not run in the harness. It proves the line is there and depends on the amount; the exact words were read by eye. Paste: [{"name": "filled tank item shows its name and its mB line", "level": 2, "covers": [], "for": ["tank"], "steps": [{"ctl": ["command", "give @s openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:16000}}]"], "expect": "Liquid XP Tank"}, {"command": "gamemode survival"}, {"command": "clear @s"}, {"hold": "openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:1000}}]"}, {"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 3}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 8}, {"photo": "tank_tip_1000"}, {"ctl": ["close"]}, {"command": "clear @s"}, {"hold": "openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:16000}}]"}, {"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 3}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 8}, {"expect_photo": {"name": "tank_tip_16000", "diff_from": "tank_tip_1000", "min_changed": 500, "region": [0.375, 0.748, 0.52, 0.779]}}, {"ctl": ["close"]}, {"command": "gamemode creative"}]}, {"name": "a tank holding 1000 mB reads 'Liquid XP Tank' in its name [b]", "level": 2, "covers": ["name is '<fluid name> Tank' when it holds fluid ('Liquid XP Tank'; the language file's \"%s Tank\")"], "steps": [{"ctl": ["command", "give @s openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:1000}}]"], "expect": "Liquid XP Tank"}]}, {"name": "a tank holding 1000 mB shows '1000 mB (6%)' in its tooltip [b]", "level": 2, "covers": ["tooltip shows '<amount> mB (<percent>%)' when it holds fluid"], "steps": [{"command": "gamemode survival"}, {"command": "clear @s"}, {"hold": "openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:1000}}]"}, {"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 3}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 8}, {"photo": "tank_item_tip_1000"}, {"ctl": ["close"]}, {"command": "clear @s"}, {"hold": "openblocks:tank[custom_data={tank:{FluidName:\"xpjuice\",Amount:16000}}]"}, {"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 3}, {"click_at": [16, 150], "size": [176, 166]}, {"wait": 8}, {"expect_photo": {"name": "tank_item_tip_16000", "diff_from": "tank_item_tip_1000", "min_changed": 500, "region": [0.375, 0.748, 0.52, 0.779]}}, {"ctl": ["close"]}, {"command": "gamemode creative"}]}]

## Resolution

### 2026-12-30T08:09:32Z · @conductor

Name read from the give message, tooltip by a photo strip; the three pass, one of them in a window (xr2), and the tooltip picture looked at.
