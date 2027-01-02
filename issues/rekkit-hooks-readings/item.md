---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: acceptably-dirty-gold
---

# rekkit_hooks::readings: a machine tells its values by name

No shared capability answers what a machine is doing (EuTile has demand only). Wanted: extension trait Readings with values(&self, host) -> Vec<(String, peripheral::Value)>, key rekkit:readings, asked without a side; buildrust, inrustrialcraft_2, rustpower_2, equivalent_rust_2 (forustry if Q6) each answer with the keys of spec 2.6. Until then ccrustsensors reads the other ports' saved data by private names, which a rename there silently breaks.
