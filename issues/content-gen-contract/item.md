---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content-gen and contract-check: 'all' face texture names do not match the sliced files

content_gen.py writes <id>:block/<name>_all for a block whose contract has faces.all, but the asset-smith's files are <name>.png, so the models of cinnabar_ore, amber_bearing_stone, amber_block, amber_bricks and arcane_wood_block pointed at missing textures. Neither check-mods nor contract-check reported it as I saw their output. Other thaumrust_3 blocks with an 'all' face may have the same fault; agree on one name and make a check fail on a missing model texture.
