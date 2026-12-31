---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_rust: elementals' demon blood shard drop ignores Looting

The original's chance is 1 - 0.6^(looting+1); the six loot_table/entities/*_elemental.json use a flat 0.4. Replace the condition with {"condition":"minecraft:random_chance_with_enchanted_bonus","enchantment":"minecraft:looting","unenchanted_chance":0.4,"enchanted_chance":{"type":"minecraft:lookup","values":[0.64,0.784,0.8704],"fallback":0.8704}}
