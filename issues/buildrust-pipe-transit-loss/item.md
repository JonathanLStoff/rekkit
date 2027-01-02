---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: high
---

# buildrust: items in transit loaded from a save are deleted when their pipe is broken

## Description

Found by additional-pipes-p10 (2026-12-30) while fixing the same fault in extra_rustpipes. The block entity removal hook can only drop items the mod has already looked up (the hook's host is LevelRandomHost and cannot look up an item key, so the mods keep a cache). Items that were loaded from a save and are still in transit were never looked up, so breaking the pipe deletes them. extra_rustpipes fix: hooks/src/glue/items.rs tick now looks up every item it holds. mods/buildrust/hooks/src/glue/pipe_items.rs has the same pattern and needs the same fix (read from code, not seen in play). Scenario to add: fill a pipe, reload the chunk, break the pipe, count the drops. Not edited: buildrust is not claimed by this lane and is part of queued builds.
