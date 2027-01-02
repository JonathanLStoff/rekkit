---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# content-gen: a horizontal block whose contract `facing` is the side away from its wall gets its model turned to the wrong side

For ropeladder it made facing=north the unrotated model; the contract's box lies at z 0, which is facing=south (steps page: facing = south()).
