---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide how the Sword of the Zephyr detects held right-click

The original is a blocking sword (onUsingItemTick). The item JSON has no use duration (no minecraft:blocks_attacks or minecraft:consumable), so the native code must follow the held button itself; if it needs the using-item state, or the original's halved damage while blocking is wanted, blocks_attacks has to be added.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-tool-sword.
