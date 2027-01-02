---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels: [tooling]
---

# fleet dispatch: an agent that runs make help is read as out of quota

## Description

models.limit_in searched the agent's whole output, tool results included; make help's own text ('hits a quota or rate limit') matched and stopped the run (thaumcraft-3-sounds, 2026-12-27 22:03, the log says rate limit status allowed). Fixed in scripts/fleet/models.py: lines of type user (tool results) are skipped. No unit test yet.

## Comments

### 2026-12-28T04:56:19Z · @conductor

Second form: an agent's own report quoted 'a vanilla or unknown model'. limit_in now returns None when the run's last result event is a success without error (194 logs clean; four real limit forms still caught). Needs a unit test.
