---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: fill impact bodies for the 16 element/modifier/paradigm keys

IMPACTS in spell/impact/mod.rs is empty, so every key returns no impact. Each lane adds its (element, modifier, paradigm) entry pointing at its stub body; the five quirk keys never get one.
