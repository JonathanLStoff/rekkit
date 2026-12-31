---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-2-scaffold
---

# ccrustsensors: the controller's programs must be lent under rom/programs/ccSensors/

Spec 2.3.3 (after the Java, mountFixedDir("ccSensors", ...)) mounts `ccSensors/<program>`; mods/computercraft/src/computer.rs `start` drops every lent file whose path does not start with `rom/`. Under rom/programs/ccSensors/ the typed name `ccSensors/console` still works. Correct the spec, or let ComputerCraft lend files at the root.
