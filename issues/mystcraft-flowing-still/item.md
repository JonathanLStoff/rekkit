---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-volcanic-lava
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-decay', '@mystcraft-contracts-b-4', '@mystcraft-unstable-block']
---

# mystcraft: Flowing and still myst lava, volcano controller

Build the flowing and still lava (light 255, basalt conversion 1 in 200 on non-zero flowing cells) and the volcano controller (light 255, random tick runs its tile entity). The volcano tile entity is read (TileEntityVolcanoController: saves the pipe-top integer, its pipe update and effects hooks are empty in 0.10.1.00; decided: port it as empty hooks with the saved integer); leave its tick hook to that part. Done: contract-check clean; their level 1, 3, 4 scenarios pass.

Size: ~90k tokens.
Covers: lavaflow, lavastill, volcanocontroller
Read first: spec Machines / devices, Hazards
Java: BlockMystLavaMoving#b, BlockVolcanoController#b
Files: mods/mystcraft/src/blocks/lava.rs, mods/mystcraft/src/blocks/volcano_controller.rs, mods/mystcraft/hooks/src/blocks.rs
