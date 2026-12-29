---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-inhibitor
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-glyphs', '@blood-magic-soul-2', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Armour inhibitor

Armour inhibitor (EnergyItems) with its deactivated and activated item states; its effect on worn omega and bound armour follows the class (the spec has no behaviour notes, so read it with java-show). LP from the owner's soul network. Done: make contract-check clean; the level 1 and 3 scenarios pass.

Size: ~100k tokens.
Covers: armour_inhibitor
Read first: spec blood_magic: item registry (slice: items)
Java: ArmourInhibitor
Files: mods/blood_magic/src/omega/inhibitor.rs, mods/blood_magic/hooks/src/glue/omega.rs
