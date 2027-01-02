---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# harness: a scenario key for 'only when mod X is not loaded' (the opposite of "with")

The three 'without the metal' nugget scenarios are true only when no loaded mod has that ingot. scripts/e2e_harness.py:1549 skips scenarios only by "with", so in a session with rustpower_2 or thermal_expansion loaded (e2e-all-mods) they would run and may fail although the port is right. Once the key exists, add it to the second scenario of tin_nugget, silver_nugget and lead_nugget.
