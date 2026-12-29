---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# Run cargo fmt on mods/blood_magic (src/spell/impact/fire_tool.rs setup_defensive lines are not formatted)

The stop hook runs cargo fmt --check on mods/blood_magic and fails; the port code is the builder's, not the contract files.
