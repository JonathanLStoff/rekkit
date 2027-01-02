---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: reword empty_space's attribute 'brings back a chest with its contents'

It contradicts the Java and the Portable Hole spec section: createHole refuses blocks with a block entity, so a chest is left in place and ends the tunnel. Suggested text: 'L3: leaves a chest and its contents in place'. The outline and the covers text in both contracts must change together. The Empty Space block entity section, which says it remembers the block entity it replaced, needs the same correction.
