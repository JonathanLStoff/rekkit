---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-mace
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-complex', '@blood-magic-paradigm-2', '@blood-magic-contracts-7', '@blood-magic-contracts-8']
---

# blood_magic: Dynamic mace: tool paradigm and melee-tool casting

ItemSpellMultiTool (601 lines, 35 methods): a tool that holds a SpellParadigmTool loaded from the crystal (setContainedCrystal, loadParadigmFromStack, dig speed per tool class from the CSE, harvest level, crit chance, duration, silk touch, fortune, item attack, tool strings). tool.rs (pure): the tool paradigm's cast and its tool-class settings: dig speed for pickaxe, shovel and axe from power 7, 9, 12, 16, 21, 27 (levels 0-5), harvest level from potency+2. Left click on an entity runs the tool impact (ToolOffensive*, ToolDefensive*, ToolDefault*, see the impact tickets); break block runs the break impact (ToolEnvironmentalEarth/Fire). Keep the CSE-only tool quirks: tool default and defensive earth change digging, not a hit; the tool's returned cost values are charged as the spec's open question says. Pay LP from the owner's soul network (core-network). Done: make contract-check MOD=blood_magic clean for dynamic_mace; L3 scenarios per tool class and break, L4 (LP powers the swing) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~170k tokens.
Covers: dynamic_mace
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Cost classes without an impact body; CSE modifyParadigm (cse/*)
Java: ItemSpellMultiTool#onLeftClickEntity, ItemSpellMultiTool#onBlockStartBreak, ItemSpellMultiTool#loadParadigmFromStack, ItemSpellMultiTool#getDigSpeed
Files: mods/blood_magic/src/spell/tool.rs, mods/blood_magic/hooks/src/glue/spell_items.rs
