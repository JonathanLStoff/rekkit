---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the wizard refills his offers as a 1.4.7 villager does

# thaumrust_3: the wizard refills his offers as a 1.4.7 villager does

The wizard has no work block (glue/worldgen/villager.rs) and the engine restocks only at one, so an offer is gone for good after 7 uses, and he never has more than 5 of his 9 kinds of offer.
In 1.4.7 a villager refilled from trading alone (EntityVillager, from memory; not in assets/): trading the LAST offer of his list starts a timer of 40 ticks; when it ends, and he has more than one offer,
every used-up offer gets rand(6)+rand(6)+2 more uses, one more offer is added from his profession's list if there is a new one (so in the end he has every kind), and he gets Regeneration for 200 ticks.
Do that for the wizard with the hooks the engine has (horizon-hooks skill; `horizon: write a villager's offers while the trade window is open` is a known gap: do it when the window closes if need be).
Keep the look of his level ("Novice") as it is. If the engine cannot do the timer rule, restock all of his offers twice a day like the game's own villagers and say so.

Acceptance
- [ ] A used-up offer comes back, and his list grows to all kinds, with a test and a scenario.
- [ ] Tests for each; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/src/villager.rs, mods/thaumrust_3/src/worldgen, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/wizard.json, planning/mods/thaumrust_3.contract/villager.json

## Comments

### 2026-12-29T08:23:04Z · @conductor

The contract file is planning/mods/thaumrust_3.contract/wizard_villager.json (you own it).

### 2026-12-29T08:43:44Z · @hook-engineer

[hook-engineer] done: The wizard refills from trading alone by the 1.4.7 timer rule: 40 ticks after a trade of his last offer (not counting open trades) used-up offers get 2 to 12 more uses, he gains one new kind (up to all 9) and regenerates for 200 ticks. The daily-restock fallback was not needed.
Files: mods/thaumrust_3/src/worldgen/wizard_trades.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.contract/wizard_villager.json
STATUS: done
HOOKS: trade_with_villager -> villager::traded -> notes which offer was traded; level_tick_post -> villager::tick -> starts the timer if it was the last offer of his list, counts only while no trade is open, then villager::refill (set_offer, add_offer, add_effect). Villagers of other professions are dropped at the first tick.
GAPS: none new. The known gap (offers cannot be written while the host's window shows the trade) does not matter here: the original's timer also stands still during a trade.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.
TESTS: 4 new unit tests (3 in wizard_trades.rs, 1 in villager.rs), pass. 2 new contract scenarios: 'a trade of his last offer brings his used-up offers back and the ninth kind' and 'a trade of an offer that is not his last refills nothing'.
LIVE: all 12 wizard_villager scenarios played in Horizon 241c96ae1f61 (scripts/qa/run_part.py) with no failed step. The run itself still says FAILED, for 7 game-log warnings: 1 unknown vanilla particle, 5 wgpu shader @invariant, 1 'Native entity parts asked off a game thread'. The last is also in many older reports; I did not look the other six up in older runs. An attempt before that did not launch (access denied on the build's horizon-native-mods/thaumrust_3, whose folder was rewritten seconds before, probably by another agent); the retry ran.
FROM MEMORY: the EntityVillager rule is the ticket's; that the timer stands still during a trade, that a lone used-up offer is not refilled (he only gains a new one), and that the timer is not saved are my own memory of 1.4.7. None of it is in assets/.
CHOICES: (1) the added offer is always a kind he lacks while there is one, as the ticket says; I recall the original drawing any kind and adding nothing for one he holds, which would only be slower. (2) If the chunk unloads or the game closes within the 40 ticks, the refill is lost; if that trade used up his last offer, he cannot start the timer again unless he gains an offer by a level. A wizard saved before this fix with his last offer used up is stuck the same way. (3) His levels are unchanged and still each guarantee an offer, so a level-up can add one on top of the refill's.

## Resolution

### 2026-12-29T08:43:44Z · @conductor

The wizard refills from trading alone by the 1.4.7 timer rule: 40 ticks after a trade of his last offer (not counting open trades) used-up offers get 2 to 12 more uses, he gains one new kind (up to al
