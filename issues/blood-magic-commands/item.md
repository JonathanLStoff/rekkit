---
created: 2026-12-28
updated: 2026-12-28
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
blocked_by: ['@blood-magic-life']
---

# blood_magic: Commands: /bloodmagic with bind, unbind, sn

hooks/src/glue/registry.rs: register /bloodmagic with its sub-commands CommandBind, CommandUnbind and CommandSN (CommandBloodMagic holds the map). Read the argument and permission bodies in the Java with java-outline and java-show on those classes; the spec does not give them. Done: the command registers, each sub-command runs its rule and the namespace check passes.

Size: ~80k tokens.
Covers: commands
Read first: spec Commands (common/commands), Gap fill: incense decay and commands
Files: mods/blood_magic/hooks/src/glue/registry.rs
