---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: runic plate is not accepted as the Soul Harden flask ingredient

mods/blood_magic/src/flask.rs:82 matches "blood_magic:base_item_16", an id no item has. Java AlchemicalWizardry.java:2669 uses baseItems meta 16 = RunicPlate. Fix: replace the key with "blood_magic:runic_plate" and delete the shortcut comment above it.
