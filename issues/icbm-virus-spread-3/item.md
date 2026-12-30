---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Virus spread must also give the contagious set (Du#doPoisonEntity: hunger 300, poison 400, wither 400 besides Virus 900)

Java PChuanRanDu calls DU_CHUAN_RAN.poisonEntity on the nearest; port gives only rustbm:virus (mods/icbm/hooks/src/glue/effects.rs:175-184). The vanilla effect mapping of ll.q/ll.s/ll.t was inferred from obfuscated names and needs checking before porting.
