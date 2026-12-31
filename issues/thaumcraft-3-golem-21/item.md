---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golem accessories are named 'Accessory: Top Hat' and so on in the original

ItemGolemDecoration#l returns 'Accessory' + ': ' + the subtype's name. The outline (features.json) has only the bare name for golem_top_hat, golem_spectacles, golem_bowtie and golem_fez, and also for golem_dart_launcher, golem_visor and golem_iron_plating.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-living.
