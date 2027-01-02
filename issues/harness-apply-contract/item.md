---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: apply a contract scenario's "settings" to the mod's config

fuel.json, gun_model_simple.json and gun_model_fancy.json carry "settings": {"<table>.<key>": value}, but nothing in e2e_harness.py, e2e_probes.py or contract_check.py reads it and planning/harness.md does not name it. Until the harness writes the value to the mod's config file, waits for the reload and restores it afterwards, these scenarios cannot pass. The three scenarios of a model file must share one screenshot folder.
