---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: spell block models do not turn with the saved input/output sides

ModelSpellParadigmBlock.render (ModelSpellParadigmBlock.java:92-186) and ModelConduit.render (ModelConduit.java:141-) rotate their parts by the input and output directions. The port's single-variant blockstates always show the output at west (x=0), though a new block's output is UP and right-click changes it, so the player cannot see the direction. The contracts say facing "none" with a static shape, which disagrees with this Java and with the ticket's 'facing is the output side'. Needs a contract correction, then an output (and for the conduit input) state or a block entity renderer; engine support for either was not checked.
