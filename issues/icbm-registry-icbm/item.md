---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:registry-commands-damage
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-registry-sulfur']
---

# rustbm: Registry: /icbm lag command, poison damage sources

The /icbm lag <radius> command (op level 2, radius 1 to 9999, removes flying blocks and blasts in range) and the poison types registered in load. Done: the command scenario passes at level 4; poison scenarios pass at level 3.

Size: ~100k tokens.
Covers: icbm_command, poison_damage, sentry_commands
Read first: spec Registry: commands, Registry: damage sources and poison
Java: MingLing#b, ZhuYaoZhaPin#load
Files: mods/icbm/hooks/src/glue/registry.rs
