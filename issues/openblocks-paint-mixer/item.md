---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks paint: mixer output overwrites the paint slot

a partly used can is replaced without a check: paint wiped

## Resolution

### 2026-12-30T22:03:42Z · @conductor

Kept as in the original: a finished mix replaces what is in the paint slot by a full can (mixer.rs). The player loses nothing but the rest of the old colour, which was mixed over on purpose.
