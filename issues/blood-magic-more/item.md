---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-5
---

# blood_magic: more scenarios tp to [0.5, 0, 1.5], a block's edge

Same slip as the apprentice orb's: archmages_blood_orb fill, altar 10000 LP cap, augmented capacity rune and others that contract-check VERBOSE=1 lists. Meant is [0, 0, 1]. The source is mods/blood_magic/gen_contracts_altar.py:411 and :584; running it again would also undo the apprentice fix. Left alone: outside the ticket, and a change makes played results stale.
