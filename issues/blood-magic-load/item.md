---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: load config file and read ritualWeakDisabled* flags into Config

Glue uses Config::default(); the Java disabled flags for each imperfect effect are not read, and the config file is not loaded in the glue.
