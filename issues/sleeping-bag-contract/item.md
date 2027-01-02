---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# sleeping_bag contract: four scenarios expect the old words of the daytime message

They wait for 'only sleep at night'; the game's block.minecraft.bed.no_sleep says 'sleep only at night'. The corrected versions are in zz_book.json as 'bk fix <name>' (contract sleeping_bag) and pass. The originals in sleeping_bag.json must be replaced by them, or they fail.

## Resolution

### 2026-12-31T16:33:43Z · @conductor

The four scenarios are replaced in sleeping_bag.json (2d07a8b23); they passed in runs bk5 and bk6 on the agent's build.
