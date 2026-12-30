---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:core-commands
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-life']
---

# blood_magic: Commands: /bloodmagic with bind, unbind, sn

hooks/src/glue/registry.rs: register /bloodmagic with its sub-commands CommandBind, CommandUnbind and CommandSN (CommandBloodMagic holds the map). Read the argument and permission bodies in the Java with java-outline and java-show on those classes; the spec does not give them. Done: the command registers, each sub-command runs its rule and the namespace check passes.

Size: ~80k tokens.
Covers: commands
Read first: spec Commands (common/commands), Gap fill: incense decay and commands
Files: mods/blood_magic/hooks/src/glue/registry.rs

## Comments

### 2026-12-29T22:42:12Z · @subagent

[subagent] partial:

### 2026-12-29T22:42:12Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
