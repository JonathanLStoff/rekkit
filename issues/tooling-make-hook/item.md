---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: soul-shards-3-2
---

# tooling: make hook-show does not show event and value types (RegisterConfigsEvent, ConfigFile, Config)

Agents may not grep horizon/, and hook-show prints the hook without its event's fields, so for a hook no mod uses yet they can only be learned from compiler errors.
