---
created: 2026-11-12
updated: 2026-12-29
type: epic
status: in-progress
priority: normal
labels:
- mod
- mod:balkons_weaponmod
- needs:rekkit_core
- path:mods/balkons_weaponmod
- tier:Std
- wave:2
beads_id: rk-vifh
---

# balkons_weaponmod

rk-vwt

## Beads import

- Beads id: `rk-vifh`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `epic`
- Created (Beads): 2026-11-07T05:45:32Z

## Decisions

### 2026-12-30T04:10:33Z · @lead

Pass 5 lead defaults (the user: pick the cleanest playable default, never ask). (1) classic-bug-policy.md section 24a binds: table weaponmod; a creative dynamite throw uses no stick, survival takes from the held stack first, then the first matching stack; a click on a second dynamite stack lights that stack; a blowgun tap under 3 ticks keeps the dart; warhammer rest = 600 ticks, kept across leaving and rejoining; a loaded musket stays loaded over a slot change; worn musket, knife, flint and steel are accepted in recipes; dispensers fire in all 6 directions. (2) Lead's own defaults for what 24a leaves open: blocks broken by the mod's blasts drop by the engine's rule (the outline allows it); the sprinting-hit 2.5x extra push is NOT applied (the original's code for it may never run); the four non-family switches (cannon-block-damage, dynamite-block-damage, can-throw-knife, can-throw-spear) default to true; the cannon shot is sent to every nearby player (the original's channel-name desync is fixed); the training dummy is worn by no attacker of any kind unless the Java read at the settlement says otherwise.
