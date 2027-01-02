---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels:
- horizon
- mod:rusty_nether_ores
---

# horizon: warning 'Native entity parts asked off a game thread' for any mod with an entity part

## Description

Horizon logs it once per run when a chunk worker builds a mob (a generated animal) while any mod has an EntityPart. rusty_nether_ores has two (armed_ore, hellfish), neither of which is made by world generation, so nothing is lost; but the line is not in the no-mods baseline, so the live harness counts it as the mod's error. Needed: no warning where no part is attached to that mob's type. A person decides whether it may go in planning/harness-allowed-warnings.txt.
