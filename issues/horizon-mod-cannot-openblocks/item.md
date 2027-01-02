---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a mod cannot write a stack whose damage is above its max damage, though /give and loot tables make them

crates/horizon-gameplay/src/api_values/stack_count.rs:149-172 uses a maximum of 0 for an item with no max_damage and refuses any damage above it (DamageExceeded). Items that keep their old metadata in minecraft:damage (decision 19) are hit in every hook that returns or stores a stack: picking a red elevator gives a white one (played; the contracts have no scenario for it). By reading the code, containers written through the hooks (rekkit_hooks::game::build) would refuse such stacks too; not played. Wanted: no upper limit when the item has no max_damage. Steps that show it: [{"key": "shift", "action": "down"}, {"wait": 2}, {"key": "shift", "action": "up"}, {"wait": 10}, {"setblock": [0, 0, 0, "openblocks:elevator[color=red]"]}, {"tp": [0, 0, -2]}, {"look": [0, 40]}, {"wait": 5}, {"ctl": ["mouse", "middle", "click"]}, {"wait": 10}, {"ctl": ["command", "data get entity @s Inventory"], "expect": "damage\\W+14(?![0-9])"}, {"setblock": [0, 0, 0, "openblocks:elevator_rotating[color=lime]"]}, {"command": "clear @s"}, {"wait": 5}, {"ctl": ["mouse", "middle", "click"]}, {"wait": 10}, {"ctl": ["command", "data get entity @s Inventory"], "expect": "damage\\W+5(?![0-9])"}]

## Comments

### 2026-12-30T23:05:23Z · @conductor

Checked in the source: stack_count.rs sets the maximum to 0 for a stack without max_damage and then refuses any damage above it. The gap is real.
