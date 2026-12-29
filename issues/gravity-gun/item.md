---
created: 2026-11-12
updated: 2026-12-29
type: epic
status: in-progress
priority: low
labels:
- mod
- mod:gravrust_gun
- needs:rekkit_core
- path:mods/gravrust_gun
- tier:Std
- wave:3
beads_id: rk-924p
---

# gravrust_gun

rk-8po

## Beads import

- Beads id: `rk-924p`
- Beads status: `open`
- Beads priority: `3`
- Beads type: `epic`
- Created (Beads): 2026-11-07T05:45:58Z

## Comments

### 2026-12-28T15:01:17Z · @conductor

Spec open questions decided (conductor, step 1; for the person to review at the end). Q1: the archive has no licence; its art and sounds are used as in the other ports and flagged for a person. Q2: two items, gravrust_gun and supercharged_gravity_gun, both named GravRust Gun. Q3: silent as the original: fail is shipped but never played, gravigun.stop has no file. Q4: the distance pull obeys the same block lists and hardness rule as a near pick up. Q5: with fuel on, creative and keepInventory players use the gun free of charge. Q6: chest-type = chests, trapped chests, ender chests, by tag.

### 2026-12-28T15:14:45Z · @conductor

Decisions from the entities and items passes. (1) Grabbable glass stays plain minecraft:glass as the original, through a block tag so a pack can add more. (2) forceCustomModel 0 always means the fancy model, because a mod cannot read the Fast/Fancy graphics setting (horizon follow-up filed); 1 and 2 work as the original. (3) A carried chest with unrolled loot must not lose it: roll the loot table before spilling the contents when it cannot be placed (bug policy: no item loss). (4) As the original, a thing still touching something when launched never joins the thrown list: no damage, no creeper explosion. For a person: first and third person hand positions were calculated from memory of 1.4.7's transforms and need a visual check.

### 2026-12-28T15:30:56Z · @conductor

All 4 spec passes done; 49 tickets validate, order checked. Part other's decisions confirmed: a screen opening ends a pull; lightning also changes an off-hand gun; spiders use the server's date; who-holds-what packets not ported; a bad setting falls back to its default. Entities spec-writer is correcting the default fuel (glowstone dust), the shadow, section 8, 2.1/2.16 and section 10 before the tickets are filed.

### 2026-12-28T15:37:49Z · @conductor

Step 1 closed, spec and skeleton committed (08e905a0) on feat/gravrust_gun. make fleet-dispatch MOD=gravrust_gun runs from the worktree gravity-gun-0b2c21, build paths set in its environment.

### 2026-12-29T08:06:26Z · @conductor

Steps 1 to 9 closed on 2026-12-29, branch feat/gravity_gun. Waits for a person (step 10).

### 2026-12-29T08:11:31Z · @conductor

gravity-gun-2 and gravity-gun-3 are older epics with the same title from the import; a person may close them as duplicates.
