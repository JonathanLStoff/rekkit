---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# contract-check calls the imaginary block bare, though the original draws it by code

BlockImaginary has render type -1 and only TileEntityImaginaryRenderer draws it, so its block model is empty on purpose. contract_check reports "the model draws nothing there" for six faces and "the blockstate does not turn the model". Its contract or the checker needs a way to say "drawn by the block entity"; the pictures of run img2 show the drawing.
