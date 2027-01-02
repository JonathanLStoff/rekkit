---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-7
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: hooks crate depends on chrono, which a packaged mod may not have

make e2e-mod MOD=oxidized_shards DRY_RUN=1 fails: mods/oxidized_shards/hooks/Cargo.toml line 20 (chrono 0.4, feature clock). The check says to use std or write it yourself. It blocks the e2e run, so also the playing of the scenarios through it.

## Resolution

### 2026-12-28T22:45:56Z · @conductor

chrono removed (oxidized-shards-no-chrono); the game's build succeeds.
