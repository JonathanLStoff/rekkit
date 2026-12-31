---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: spec outline says two vanilla effects for chemical and a vanilla effect for contagious

The outline (blast_chemical, blast_contagious) contradicts itself and the Java: ExDuQi.doPoisonEntity gives chemical Toxin + confusion + hunger + weakness (three vanilla) and contagious Virus + blindness + hunger + weakness (three vanilla). Implemented the Java; the contract scenario should match it.
