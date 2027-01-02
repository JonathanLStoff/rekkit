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

# openblocks: corrected scenario: stack size, damage and glint

The inventory step prints no default components, so the steps can never pass; a command tests the held item. Passed in img15. Paste: {"name": "a new epic eraser: stack size 1, max damage 15 and the glint [b]", "level": 1, "covers": ["registered, stack size 1, max damage 15 (durability bar), glint, creative tab OpenBlocks, texture epic_eraser"], "steps": [{"hold": "openblocks:epic_eraser"}, {"ctl": ["command", "execute if items entity @s weapon.mainhand openblocks:epic_eraser[max_stack_size=1,max_damage=15,enchantment_glint_override=true]"], "expect": "(?i)test passed"}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Steps pasted into epic_eraser (held item tested by command); passes in im3/im4.
