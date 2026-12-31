---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:5
- story
blocked_by: ['@icbm-1-spec']
---

# rustbm: 5 Extract assets

## Description

## Comments

### 2026-12-28T08:21:48Z · @asset-smith

[asset-smith] partial: RustBM originals cut and copied: 47 item, 78 block, 44 entity, 7 gui, 22 sounds; contract-check clean; check-mods COMPLETE still fails on content-author gaps only.
Files: mods/icbm/asset-map.json
TEXTURES: 78 block, 47 item, 7 gui (44 entity models). SOUNDS: 22. UNMAPPED: rocket_launcher (item: Java passes no texture; no sprite chosen); turret_platform (block: no sprite source found); 13 minecarts <kind>_minecart (items.png 135-147 are transparent in the original); s_mine side face (blocks.png 104 transparent; top/bottom cut); sentry gui@.png (not gui_*; skipped); proximity_detector cut as one face (no face split in spec). Sheets are 512x512 (32 px cells), so asset-map resolution is 32, not 16. All missile items use items.png 32 (only sprite in that row; 33-53 are blank). sounds.json is in sounds/ (owned path) and its format is unverified; the content-author may need it at assets/icbm/sounds.json. Explosion jar sheets are identical to the others. GENERATED: none.

## Resolution

### 2026-12-28T08:22:39Z · @issuectl

Settled: sounds.json moved to assets/icbm; carts use the vanilla minecart sprite (ItChe has no texture file).

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
