---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks crane: scaffold must declare the crane's submodules

The crane's code tickets name src/crane/whitelist.rs, smooth.rs, carried.rs, magnet.rs, control.rs, backpack.rs, ends.rs, draw_backpack.rs, draw_line.rs and hooks/src/crane/ files that base-scaffold does not declare (it writes one doc-comment mod.rs per group). Either base-scaffold declares these names, or a conductor rule says who adds them to src/crane/mod.rs; no ticket may list mod.rs.

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

base-scaffold declares every module named in any ticket.
