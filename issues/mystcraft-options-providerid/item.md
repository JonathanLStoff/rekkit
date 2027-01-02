---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: mystcraft-2-scaffold
---

# mystcraft: options.providerId has no effect

The age world provider id is parsed but ages.rs never reads it; wire it to age world creation or remove the key. Horizon may not expose a provider choice.
