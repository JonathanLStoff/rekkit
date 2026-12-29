---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: per-side face rendering for block entities (paradigm and conduit TESR)

The original draws the paradigm and conduit with TESRs rotated to the input and output sides (ModelSpellParadigmBlock.render, RenderConduit). A block model with one texture per id cannot show the saved input and output sides. Needs a native block-entity render hook that reads inputFace/outputFace.
