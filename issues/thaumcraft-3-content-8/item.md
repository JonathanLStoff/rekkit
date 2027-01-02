---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: content-gen asks for item JSON of nuggets that other mods own

content_gen.py lists tin_nugget, silver_nugget and lead_nugget under 'Yours to write' although their contracts have shared_with, which is what caused thaumcraft-3-tin-7. It should skip items with shared_with. The lang keys, models and items/ files it made for them under assets/thaumrust_3 are for items that do not exist.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
