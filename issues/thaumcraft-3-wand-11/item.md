---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the wand tooltip scenarios cannot tell an invisible line from a drawn one

'wand_of_the_apprentice B: its tooltip changes with the vis it holds' (and its siblings for the adept and thaumaturge wands) only asks that the picture differs from the one with 0 vis. The tooltip box alone grows with a transparent line, so the check probably passed with this bug present (not run against the old code). It should look at the text's own pixels, for example grey ones in the second line. Contract files are the test-smith's.

## Resolution

### 2026-12-28T23:28:25Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
