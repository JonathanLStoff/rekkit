---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
labels:
- step:8
---

# computercraft: a machine's state is not read when the field on is missing

Seen in the all-mods game of 2026-12-29 (build 241c96ae1f61-675de34eff3f): `[rekkit_hooks_computercraft::machine] a machine's state was not read: missing field "on" at line N column N`. A saved machine without the field `on` loses its state. Not looked into.
