---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: spell blocks need "occludes": false

BlockSpellParadigm.java:58-64 and BlockConduit.java:56-66 return false for isOpaqueCube/renderAsNormalBlock, but content/data/blood_magic/horizon/block/{particle_generator,self_augmentator,melee_aggregator,tool_forger,spell_conduit}.json use the stone template without "occludes": false (blood_altar.json has it), so neighbouring faces are probably culled behind the thin model. crucible_of_fire.json lacks it too; check the other effect, modifier and enhancement blocks. Content files, outside this ticket.
