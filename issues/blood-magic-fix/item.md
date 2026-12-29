---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: fix unresolved mod_api import in src/alchemy/effects.rs so clippy can run

cargo clippy for mods/blood_magic fails with E0432 at src/alchemy/effects.rs:4 (use mod_api::Registrar), which blocks type-checking of every blood_magic module including altar/comparator.rs.
