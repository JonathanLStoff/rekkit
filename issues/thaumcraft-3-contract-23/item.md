---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 contract: config.json still lists backup_interval and backup_files in defaults

The ticket and the spec leave both options out and the port does not write them, but planning/mods/thaumrust_3.contract/config.json `defaults` has them (60 and 10). Contract files are not mine to edit.
