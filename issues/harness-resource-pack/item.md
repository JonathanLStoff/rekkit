---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: openblocks-4-check
---

# harness: the resource_pack step cannot work in scripts/qa/run_part.py (and try.py): it opens the pau

harness: the resource_pack step cannot work in scripts/qa/run_part.py (and try.py): it opens the pause menu with Escape, which run_part skips while no screen is open, so it fails after 180 s. --start-pack works
