---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- block
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: block warded_glass

Differs from the original (live 7_break), for content-author:
- {'block': 'thaumrust_3:warded_glass[down=false,east=false,north=true,south=false,up=false,west=false]', 'error': 'timed out before the block broke', 'held': {'components': '{"minecraft:damage":67}', 'count': 1, 'damage': 67, 'durability_left': 1964, 'item': 'minecraft:netherite_pickaxe', 'max_damage': 2031}, 'pos': [182, 100, 0], 'ticks': 602}

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:11Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
