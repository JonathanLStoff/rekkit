---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# harness: a selector that already has x, y, z gets a second x=, y=, z= and the command is refused

The magic_mirror contract asks 'data get entity @e[type=minecraft:item,x={x},y={y},z={z},dx=0,dy=1,dz=0,limit=1,sort=nearest] Item.count'. What is run has 'x=..,y=..,z=..,distance=..32' added, and the game answers "Option 'x' isn't applicable here". It fails 8 magic_mirror scenarios. scripts/e2e_harness.py has large uncommitted changes, which may be the cause; not checked.

## Resolution

### 2026-12-29T04:09:47Z · @conductor

Fixed: near() in scripts/e2e_harness.py leaves a selector alone that has its own x= or distance=.
