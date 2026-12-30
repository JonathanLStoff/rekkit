---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: anvil_minecart contract L3 says it primes on powered TNT, the Java says rail only

The contract (planning/mods/icbm.contract, minecart scenarios) says the cart primes when on a powered TNT or rail block. EChe.java:75 checks only Block.rail (amq.aJ.cm) and B(x,y,z); there is no TNT test in the original. Scenarios are the test-smith's: correct the L3 text to the rail.
