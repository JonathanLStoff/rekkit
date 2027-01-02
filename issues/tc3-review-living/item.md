---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review golems, mobs, the wizard and trades

# thaumrust_3: review golems, mobs, the wizard and trades against the Java

Check mode of the parity-critic, for this part of the mod only (all of it is new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`), and every hook checks its namespace. Take the behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so.

Files (under mods/thaumrust_3): src/golems, src/golem_screens*.rs, src/marker.rs, hooks/src/glue/entities, the golem screens and markers under hooks/src/glue/blocks

Also settle these open questions of earlier agents by reading the Java (answer each in one line of the notes; a real difference is a follow_up):
- check that a golem under water does not become a drowned
- check the outline covers the villager trade for chicken nuggets
- check whether baby angry zombies should drop nothing
- decide the zombie wizard villager's profession texture
- decide what shift-click does with a whole stack in the advanced stone golem
- decide whether the giant zombie's anger is saved
- golem accessories are named 'Accessory: Top Hat' and so on in the original
- iron_golem_guardian_entity contract summons husks without setting a difficulty
- spec: golem base health is not 10 for every worker
- outline: add firebat attributes for its drops and for summoned ones
- contract_b iron_golem_guardian_entity: the block the guardian is placed on may hide the husk
- markers contract A: check the home chest is empty after the marker is removed in the earlier marker files

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:25:03Z · @parity-critic

[parity-critic] partial: Stopped at the 200k context limit. Compared with the Java: golem state, golem body, the iron guardian's fight, the wood golem's gathering, the pure supply rules, both zombies, the wisp's and the firebat's server parts, the wizard's trades and skin. Four findings: 1 confirmed medium, 1 medium that needs one engine check, 2 low. The other golem jobs, all golem screens, the markers and the rendering were not read.
READ AND SAME AS THE JAVA, apart from the follow_ups: src/golems/state.rs and src/golems/supply.rs; glue golems/body.rs, guard.rs, gather.rs (to its Fetch goal); mobs/zombies.rs, wisp.rs, firebat.rs (lines 1-760); src/worldgen/wizard_trades.rs and glue worldgen/villager.rs. The hooks of these files check their entity kind first. supply.rs was compared with getMissingItems, AITakeHomeInv#c and AIPlaceProvideInv#c only.

NOT READ (left for a fresh agent): glue golems/goals_common.rs, errand.rs, supply.rs, provide.rs, harvest.rs, water.rs, essence.rs, darts.rs, lid.rs, render.rs, render_extras.rs; src/golem_screens.rs, src/golem_screens_advanced.rs and their glue, including whether the players switch turns on only with server PvP (EntityGolemWarrior#setAttackPlayers); src/marker.rs and glue blocks/marker.rs; firebat.rs from line 760; wisp_look.rs; falling_goo.rs, projectiles.rs, special_items.rs; the wizard tower.

CHECKS NOT RUN: make contract-check and make agent-gate. The budget ended first, and the conductor said not to run cargo while others edit.

OPEN QUESTIONS
1. Golem under water: settled. hooks/src/lib.rs:517 cancels living_conversion_pre for every golem and living_drown is cancelled too. Read in the code, not seen in the game.
2. Chicken nugget trade in the outline: settled, it is there (24-31 for 1 emerald, listed twice) and equals VillageManager:16 and :18.
3. Baby angry zombies: they should drop nothing (1.4.7's living death skips drops for a child; from knowledge of vanilla, that code is not in the archive). See the follow_up.
4. Wizard's profession texture: settled, keep it. It is opaque on every face of the villager model, as the original's wizard.png is. Not checked: whether the game draws a level badge over it, which the original has not.
5. Shift-click of a whole stack in the advanced stone golem: the spec already decides it, the limit of 1 holds. GolemState::slot_limit and set_filter cut to 1; the screen's own shift-click code was not read.
6. Giant's anger: the original does not save it, the port does. See the follow_up.
7. Accessory names: settled for the three looked at in en_us.json (Top Hat, Fez, Visor), all 'Accessory: ...'.
8. Husks without a difficulty in the guardian's contract: not checked.
9. Golem base health: settled in the outline and the code: 10 is only the base class's (EntityGolemBase#aT), each kind's section gives its own, and state.rs has 10, 15, 8 and 40. Read in the Java for the base and the guardian only.
10. Firebat drops and summoned ones: the outline covers both. Whether the contract has scenarios for them was not checked.
11. Block hiding the husk in contract_b: not checked.
12. Home chest empty in the earlier marker files: not checked.

VERDICT: fail

## Resolution

### 2026-12-28T21:27:28Z · @conductor

Part reviewed; the rest in tc3-review-golemjobs and -golemlook.
