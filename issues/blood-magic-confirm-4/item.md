---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: confirm paradigm enhancement and limit semantics from Java

Chain::apply enhances the paradigm with an empty buffer with no limit check, read from spec wording. Java TESpellEnhancementBlock#applySpellChange and the SpellParadigm enhance method were not read; confirm whether the paradigm is capped.
