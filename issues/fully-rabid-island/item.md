---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: contract scenario 'Iron Plating gives an iron guardian 4 armour .. bars the Bowtie [b]' loses its golem before the hit

golem_iron_plating.json:1885. interact_entity finds no iron_golem_guardian within 8 blocks, the plating is not used up (got 2, expected 1), and every later step fails with 'No entity was found', so it never measures the armour. The first scenario of the same file does measure 7.2. Cause not looked into.

## Resolution

### 2026-12-29T05:12:19Z · @conductor

Passes on build 732256509bdf in a loaded strip (probe R37).
