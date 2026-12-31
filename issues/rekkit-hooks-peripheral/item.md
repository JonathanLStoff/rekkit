---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: acceptably-dirty-gold
---

# rekkit_hooks: peripheral capability, and ComputerCraft asks neighbours for it

Needed for ccrustsensors 2.3 and 2.10, and by queued misc_peripherals. Around::look, World::methods and World::call in mods/computercraft/hooks/src/glue/around.rs accept only computercraft: ids, and only a drive's disk can be mounted. Needed: type, methods, call with a shared value type, read-only mounts present before rom/apis loads, attach and detach. Spec 9.1. Must come before the controller and Lua tickets.
