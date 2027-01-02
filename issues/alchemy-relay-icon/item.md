---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# Alchemy relay icon path: blocks/SimpleTransCircle, not models/

BlockReagentConduit.func_149651_a (:24-26) registers AlchemicalWizardry:SimpleTransCircle as the block icon for all sides; the models/ texture is the TESR model. The contract uses textures/blocks/SimpleTransCircle.png.
