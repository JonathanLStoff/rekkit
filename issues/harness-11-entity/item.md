---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# harness: 11_entity cannot summon thaumrust_3:falling_flux_goo and find it

EntityFallingFluxGoo#j_:70-79 removes the entity in its first tick unless it is inside flux goo, so a plain /summon in air leaves nothing to find or photograph. Stage 11, as planning/harness.md describes it, summons every entity_type and fails one that does not exist. It needs an exemption or a summon inside goo; the port must not drop the rule to pass.
