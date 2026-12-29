---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: ritual.rs break_block is not a BlockPart method, so blood_magic hooks do not compile

mods/blood_magic/hooks/src/glue/ritual.rs:112 gives E0407; the lib fails, so clippy cannot lint the spell glue. Owned by the ritual worker.
