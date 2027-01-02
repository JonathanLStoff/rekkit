---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: enchant sub-module declarations have no owner

base-scaffold makes src/<group>/mod.rs a one-line doc comment and the conductor says no ticket lists it, so the enchant files src/enchant/{luck,choice,store,commands,last_stand,explosive,registry}.rs, src/enchant/pranks/*.rs and the hooks counterparts have no declared module line. The conductor must confirm the scaffold declares the enchant module tree (or name the ticket that adds the lines) before enchant tickets run.

## Resolution

### 2026-12-29T23:07:55Z · @issuectl

base-scaffold declares every module named in any ticket.
