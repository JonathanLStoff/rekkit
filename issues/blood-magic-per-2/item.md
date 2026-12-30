---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: per-ritual LP costs are not options

BloodMagicConfiguration reads each ritual's activation and upkeep cost from the config (lpCosts); the port has the defaults hard-coded, as src/config.rs notes.
