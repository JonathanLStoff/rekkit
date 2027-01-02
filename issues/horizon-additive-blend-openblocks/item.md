---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: additive blend for world quads (guide shape markers use GL 770/1 additive in the original)

make hook-find TEXT=additive finds nothing; the quads host call is alpha-blended only, so the guide shape looks different from the original until an additive pipeline exists

## Resolution

### 2026-12-29T23:02:29Z · @issuectl

Not a gap: PipelineBlend::Additive in the mod's own pipeline, drawn with pipeline_quads.
