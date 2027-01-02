---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-5
labels:
- key:machines-assets
- mod:advanced_rustchines
- role:asset-smith
- step:5
- ticket
blocked_by: ['@advanced-machines-scaffold']
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Extract the original's textures

Slice ic2/sprites/block_advmachine.png (columns 0 to 2, rows 0 to 11) and take refinedIronDust.png and the three GUI sheets. Done: every face and sprite the contracts name has a file.

Size: ~60k tokens.
Covers: refined_iron_dust
Read first: spec 3. Machines / devices, 4. Tools, armor, items
Files: mods/advanced_rustchines/asset-map.json

## Comments

### 2026-12-29T22:53:38Z · @asset-smith

[asset-smith] done: Extracted all original art: 36 block face textures (3 machines x 6 faces x idle/active) sliced from block_advmachine.png, 3 GUI sheets and refined_iron_dust copied. The archive holds no sounds. asset-map.json has 36 slices and 4 copies, all origin original.
Files: mods/advanced_rustchines/asset-map.json, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_bottom.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_top.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_back.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_front.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_right.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_left.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_bottom_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_top_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_back_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_front_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_right_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/centrifuge_extractor_left_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_bottom.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_top.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_back.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_front.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_right.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_left.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_bottom_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_top_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_back_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_front_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_right_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/rotary_macerator_left_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_bottom.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_top.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_back.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_front.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_right.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_left.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_bottom_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_top_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_back_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_front_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_right_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/block/singularity_compressor_left_active.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/gui/centrifuge_extractor.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/item/refined_iron_dust.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/gui/rotary_macerator.png, mods/advanced_rustchines/content/assets/advanced_rustchines/textures/gui/singularity_compressor.png
Block textures: advanced_rustchines:block/<machine>_<bottom|top|back|front|left|right>[_active]; machine = rotary_macerator, singularity_compressor, centrifuge_extractor. left = sprite row 4 = west when facing north; right = row 5 = east. GUI: textures/gui/<machine>.png (256x256; bolt at 176,0, arrow at 176,14). Item: advanced_rustchines:item/refined_iron_dust. Pixel-identical in the original (not bugs): left = right = back within every machine and state; rotary_macerator front and sides idle = active, only its top changes; singularity_compressor changes only its front; centrifuge_extractor changes front, back and sides; all bottoms are the same picture. Checks: contract-check OWNER=asset-smith passes; check-mods passes; contract-check without owner and check-mods COMPLETE=1 fail with 4 'missing -> content-author' (3 blocks, 1 item) until the content ticket. contract-check cannot have compared the blocks' pixels yet, because they are not in the port: rerun it after the content ticket. A contact sheet was checked by eye.

## Resolution

### 2026-12-29T22:53:38Z · @conductor

Extracted all original art: 36 block face textures (3 machines x 6 faces x idle/active) sliced from block_advmachine.png, 3 GUI sheets and refined_iron_dust copied. The archive holds no sounds. asset-
