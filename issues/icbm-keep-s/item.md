---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-5-extract
---

# rustbm: keep the S-mine launch in SavedBlast so a reloaded mine flies the original arc

The S-mine's launch (drift and lift) is random at start and is not saved; after a reload s_mine.rs uses a fixed mid arc (shortcut comment). SavedBlast or Source needs a field for it, in blasts/mod.rs, which this bead does not own.
