---
created: 2026-11-12
updated: 2026-12-28
type: epic
status: in-progress
priority: low
labels:
- mod
- mod:oxidized_pressure_plates
- needs:rekkit_core
- path:mods/oxidized_pressure_plates
- tier:Std
- wave:3
beads_id: rk-z9kk
---

# oxidized_pressure_plates

rk-dy0

## Beads import

- Beads id: `rk-z9kk`
- Beads status: `open`
- Beads priority: `3`
- Beads type: `epic`
- Created (Beads): 2026-11-07T05:46:03Z

## Comments

### 2026-12-28T14:54:05Z · @conductor

Decisions after the map round. Q2 names: keep the original's identical names for obsidian and mossy plates (the port is the original). Q3 shroud: Horizon's terrain sprites are loaded from texture files, not atlas definitions (atlas paletted_permutations keeps alpha, crates/horizon-assets/src/palette.rs, but only reaches items and mod-registered atlases), so shrouded plates use derived textures: the vanilla texture's exact colours with alpha 28 (world) and 128 (item). shroudAlpha is therefore a constant 0.11, no setting. These derived files copy vanilla pixels, so step 11 Own art (or a person) must settle them before a release. Q4 template: to be settled by the step 3 code ticket. Q1 licence (CC BY-NC-ND): a person decides before release. Part mode: one spec-writer does all 4 parts in order, the whole source is ~900 lines.

### 2026-12-28T15:23:01Z · @conductor

Contracts: both writers agree on every fact (differences were only the spec key and the recipe notation, all 14 recipes proven equal by script), merged; no third agent was needed. For step 7: asset-map.json marks the six shrouded textures 'derived', which release_plan.py does not count as original art; they hold Mojang's pixels, so set the origin that keeps the mod a pre-release until a person decides.
