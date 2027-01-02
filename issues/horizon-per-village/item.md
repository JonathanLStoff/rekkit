---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# horizon: a per-village random limit for a pool element

lithostitched:limited takes a fixed `limit`. The original rolls 0 or 1 for each village (VillageManager:23-25). With an int provider for `limit`, rolled once per structure start, the tower could have the original's weight of 15 and exactly its odds in every kind of village, instead of weight 1 and 35-55%.

## Resolution

### 2026-12-28T22:36:07Z · @conductor

Taken into the contract and the spec.
