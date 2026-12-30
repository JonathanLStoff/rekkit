---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-5
---

# blood_magic: teleposer blacklist ignores the :meta part

glue/teleposer.rs listed() matches modid:name only (its own shortcut comment). BloodMagicConfiguration#buildTeleposerBlacklist:479-498 matches id and meta, * for any.
