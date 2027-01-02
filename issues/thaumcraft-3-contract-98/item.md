---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: accessory names lack the 'Accessory: ' prefix

The contracts of golem_top_hat, golem_spectacles, golem_bowtie, golem_fez, golem_dart_launcher, golem_visor and golem_iron_plating have name 'Top Hat' and so on, but ItemGolemDecoration#l (lines 26-30) shows 'Accessory: Top Hat', as the corrected spec and en_us.json do. The code and content are right; the contract's name field is not.

## Resolution

### 2026-12-28T19:27:09Z · @conductor

The seven contracts' names have the prefix now.
