---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# names.md lacks several obfuscated ItemTastyClay and ItemWrench method names

func_77849_c (onFoodEaten), func_77848_i (setAlwaysEdible), func_77637_a (setCreativeTab), func_77662_d (isFull3D) and func_71038_i (swing item) are used by ItemTastyClay and ItemWrench but are not in planning/mods/openblocks.names.md. The contracts name them by what they do instead of guessing.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

The five names were added to openblocks.names.md.
