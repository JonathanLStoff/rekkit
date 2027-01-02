---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# tooling: turn WorldGenMound's block placements into a structure template

og-mound-template is blocked without it: about 2,450 lines of single placements, which no agent may read whole. A person or the conductor must approve the converter.

## Comments

### 2026-12-27T22:47:00Z · @conductor

Approved by the person, 2026-12-27: a script may convert WorldGenMound's block placements into a structure file for the port. The approval covers that class only. No agent reads the class whole; the script prints counts and unknown lines, never the source.

## Resolution

### 2026-12-27T22:48:33Z · @conductor

scripts/convert_mound.py: 2,446 blocks, 19x16x19, every line of the class accounted for (it stops on an unknown one). Trial output target/mound/burial_mound.nbt read back correctly; not yet placed in the game.
