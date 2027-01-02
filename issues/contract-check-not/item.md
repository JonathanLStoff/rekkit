---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check does not report uncovered attributes of features

infusion_crafting's 'the NBT kind needs one listed tag on every input' has no scenario, yet contract-check VERBOSE=1 does not list it, while it lists such attributes for blocks and items. An untested feature attribute can pass the gate unseen.
