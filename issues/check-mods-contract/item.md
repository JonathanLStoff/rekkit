---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# check-mods and contract-check miss textures named by the amber and warded models

With COMPLETE=1, check-mods does not list amber_block_all.png, warded_glass_all.png or the others although the models name them and they are absent, while it does list such files for the crucible. contract-check OWNER=asset-smith passed with no texture for these blocks at all. Cause not checked; possibly only blocks already registered are checked.
