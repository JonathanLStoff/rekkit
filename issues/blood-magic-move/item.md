---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: move Paradigm to spell/paradigm.rs or re-export it

Paradigm is defined in spell/chain.rs because paradigm.rs is not owned by this bead. The paradigm lane should import it from chain.rs or move it, to avoid two definitions.
