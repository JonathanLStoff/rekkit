---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: confirm that the biome's c() in WorldGenHilltopStones#a means snowy

WorldGenHilltopStones:57 grows vines only when !biome.c(). The spec and contract take c() as snowy but ask to confirm it, and this ticket's Java does not show it. layout() takes it as the `snowy` argument, so only the caller changes if it means something else.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
