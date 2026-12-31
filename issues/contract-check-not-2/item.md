---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: does not check feature contract files beyond JSON and an expect step

On a feature's file it reports nothing for an unknown step name (expect_itemm), an id that is not in the outline, a covers text that matches no attribute, or no scenarios at all. A feature's untested attributes are therefore not held as blockers. Reproduce: target/fleet/check_arcane23.py and check_arcane23b.py.
