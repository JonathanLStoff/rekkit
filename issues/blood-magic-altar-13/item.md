---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: altar output should re-check the tier at completion

Java getItemForItemAndTier runs with the altar's current tier when crafting finishes; cycle.tick passes only the stack, so the glue cannot. Needs a tier argument in the cycle's output callback (cycle.rs is not owned by this bead).
