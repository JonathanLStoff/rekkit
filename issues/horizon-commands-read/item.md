---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun
labels: [horizon]
---

# horizon: commands read a mod's own block tags as at launch

`/data`, `/fill` and other commands that match a block tag (`#gravrust_gun:...`) read a native mod's own block tags as they were at launch (`block_input_matches`), so a tag changed by a data pack and `/reload` is seen by the mod but not by commands.
