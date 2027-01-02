---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: letting go of the Wand of Fire early costs uses, in the original it is free

Owner: hook-engineer. Severity: low to medium, needs a ruling. Port: hooks/src/glue/items/attack_wands.rs:264-296 (Stream::charge) wears the wand by the ticks of every pull, for Fire as for Lightning. Java: ItemWandFire:68-76 sets chargecount = 0 first and then calls damageWand(stack, player, chargecount), so releasing early wears 0; only a pull that runs its full 50 ticks is charged, at the next right click (ItemWandFire:33-40). ItemWandLightning:141-149 passes 'charges' and does wear on release. It looks like a slip of the original. I did not read the spec section 'Wand of Fire': if it already rules on this, close this. Otherwise either make an early release of Fire free, or write the charge down in the spec as a deliberate fix.

## Resolution

### 2026-12-28T21:20:33Z · @conductor

Decided by the person on 2026-12-27: it costs its uses, also when let go early (spec, Wand of Fire).
