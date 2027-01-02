---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: decide on the backup_interval and backup_files options

Config:396-401 has both (60 minutes, 10 files) and the spec's Config summary names aura backups, but src/config.rs has neither and the spec's Config file section leaves them out. Not checked whether the port makes aura backups at all.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Decided: left out. The aura is saved with the world's own saves; the spec says so.
