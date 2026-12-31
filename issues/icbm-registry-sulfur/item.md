---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:registry-world-ore-tab-sounds
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-registry-config']
---

# rustbm: Registry: sulfur ore generation, creative tab, sounds

Ore generation as in GenLiu (25 tries per chunk, to y 40, only next to lava, 15 steps per try, quirk kept), the RustBM creative tab with its icon, and the 18 sound files loaded under rustbm/. Done: contract-check clean for sulfur_ore; the sulfur ore scenario passes at level 7.

Size: ~120k tokens.
Covers: sulfur_ore, sulfur, sulfur_ore_generation, creative_tab, sounds
Read first: spec Registry: sulfur ore generation, Registry: creative tab, Registry: sounds
Java: GenLiu#generate, GenLiu#nearLava, ShengYin#loadSoundEvents
Files: mods/icbm/gen_registry.py, mods/icbm/hooks/src/glue/registry.rs
