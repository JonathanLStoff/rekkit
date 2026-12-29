---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: Rituals.onRitualBroken generic handling

The shared broken-path logic in Rituals was not read; only the per-ritual Ritual::broken hook is wired.
