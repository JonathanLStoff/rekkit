---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
labels:
- step:5
- mod:oxidized_pressure_plates
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: shrouded textures hold vanilla pixels but count as our own art

mods/oxidized_pressure_plates/asset-map.json gives the six shrouded textures `origin: derived`. scripts/release_plan.py and the asset ledger count that as our own finished art, but the files hold Minecraft's own pixels with only the alpha changed.

Do: set `origin` to `original` for the six copies; keep `derived_from` and `alpha` (contract-check reads them), and say in `notes` that they are held as original art until a person decides or they are redrawn (step 11). Then run `py -3 scripts/update_asset_ledger.py`.

Done: planning/replaced-assets.json lists the mod with 6 remaining originals; `make contract-check MOD=oxidized_pressure_plates` is still clean.

## Comments

### 2026-12-28T15:56:07Z · @asset-smith

[asset-smith] done: The six shrouded textures now have origin original; the ledger lists the mod with 6 remaining originals.
Files: mods/oxidized_pressure_plates/asset-map.json, planning/replaced-assets.json
STATUS: done. TEXTURES: 0 changed (6 block textures relabelled, derived_from and alpha kept), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none. Ledger: replaced 0, remaining_original 6, complete false. contract-check (all owners and asset-smith) and check-mods COMPLETE=1 pass. A person still has to decide on the six textures, or they are redrawn in step 11 (stated in the asset map's notes).

## Resolution

### 2026-12-28T15:56:07Z · @conductor

The six shrouded textures now have origin original; the ledger lists the mod with 6 remaining originals.
