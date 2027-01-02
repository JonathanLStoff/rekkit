---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-8
---

# planning/harness.md says the attack step replies value; it replies health and health_before

The steps table and the measurements row say {"attack": type, "save": name} keeps the health lost, but the reply is {health, health_before, hit} without value, so every scenario written from it fails. Either make the harness add value (health_before - health) or correct the text.
