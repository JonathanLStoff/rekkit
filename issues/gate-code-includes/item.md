---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels: [tools]
---

# gate: code that includes content files passes, but the packed bundle cannot build

`make agent-gate` and `make check-mods` build a mod inside the repo, so an include_str! of a content/ file passes there and breaks the packed bundle (12 errors in the thaumrust_3 game build).
Wanted: the gate refuses include_str!/include_bytes!/include! of a path leading out of the bundle's src outside #[cfg(test)], or builds the staged bundle.
