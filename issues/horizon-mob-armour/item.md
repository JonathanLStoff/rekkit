---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels:
- horizon
- mod:thaumrust_3
---

# horizon: a mod mob's armour attribute cannot be read or changed

An entity type of a mod with `"minecraft:armor": 8.0` in its `attributes` takes hits as with armour 8 (a 10 point mob_attack takes 8.8), but `/attribute @e[...] minecraft:armor get` answers "has no attribute Armor", `data get entity ... attributes` does not list it, and a native `set_attribute_base("minecraft:armor", 12)` changes nothing. A vanilla zombie answers 2.0. max_health, movement_speed and attack_damage of the same mob work. thaumrust_3 works round it in its damage hook (tc3-golem-armour).
