---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: a large saved schematic is written to the portal's data every tick while it is built

the whole placement queue is saved as JSON each tick; at the 32768-block limit that is a few MB a tick for about 500 ticks. The shipped buildings (at most 841 blocks) are far below it
