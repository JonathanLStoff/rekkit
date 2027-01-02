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

# openblocks: src/imaginary/colours.rs is not formatted

cargo fmt --check fails on lines 47-51 (the assert over 0..=0xFF_FFFF) and stops every agent's stop hook. The file belongs to the imaginary group, so it was left alone; `rustfmt --edition 2021 mods/openblocks/src/imaginary/colours.rs` mends it.

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Formatted (by the paint agent, line breaks only); fmt is clean.
