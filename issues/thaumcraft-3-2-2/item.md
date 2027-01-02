---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- mod:thaumrust_3
- step:2
- story
blocked_by: ['@thaumcraft-3-1']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: 2 Scaffold

## Description

## Comments

### 2026-12-27T23:21:44Z · @conductor

Test commands are fixed in the spec ('Test commands') and in the text of 133 contract tickets, because each contract would otherwise invent its own; the bore's contract A set the form. The levitator (A, B) and door (A) agents started before this: check their commands in make contract-compare. At the dispatcher's next pause: make fleet-tickets files the new ticket lk-test-commands, then compare the tracker with the ticket files (links and text), because the filing does not update existing tickets: o3-research-player gained an after. First ticket's real cost: 276k billed for 1 of 134 contracts.

### 2026-12-27T23:32:45Z · @conductor

scripts/fleet/tracker.py fixed: close_issue trims the summary, which issuectl refused when the 200 character cut ended in a space (thaumcraft-3-arcane-22 stayed open; closed by hand). The dispatcher running since 18:13 still has the old code: at each wake, close tickets its log calls 'report filed, still open'. Goes away at its next start.

### 2026-12-27T23:49:13Z · @conductor

Test commands extended with node info, node drain and flux_event after contract agents reported the need. The aura and flux contracts written before this (o2-test-aura-*) use long waits and 'node flux ... 0' instead: move them to the new commands when contract-compare settles that pair. The unit tests for recipe NBT matching belong to o1-recipe-match.

### 2026-12-28T01:04:44Z · @conductor

20:04 pause: hud-2 accepted and closed (contract A covers the particles). lk-test-commands filed; tracker and ticket files equal again. tc3-contract-crucible-fix blocks be1-crucible-melt: give it to a test-smith at the contract-compare round (it edits both folders, which the ticket check does not allow as a ticket). 61 of 134 contracts done, 13.0M tokens (213k each).

### 2026-12-28T01:07:30Z · @conductor

contract-compare on the first 62 contracts: 178 differences, about 110 of them layout only (id, type, attributes copied or not, empty values). A layout line is added to the text of the contract tickets not yet written. At the compare round, ignore layout; settle real ones, e.g. empty_space faces.all (tunnel.png or ss_core.png#255), arcane_worktable slot order, golem armor. The changed ticket texts are only in the plan files until the next pause: run cmp.py and repair.py then.

### 2026-12-28T01:46:28Z · @conductor

Test command added: config get|set (in memory, operators only), asked for by the regen and config contracts. Second player, rejoin, tooltip text and sound names are for unit tests. At the pause: cmp.py and repair.py; lk-test-commands must come after the config module.

### 2026-12-28T02:12:28Z · @conductor

Spec corrected in 36 sections from the contract writers' follow-ups ('Corrected from the Java (2026-12-27)' in thaumrust_3.parts, merged). Decisions: worktable and altar never drop an uncrafted result (dupe); smart tallow golem has one slot; advanced stone golem's limit 1 holds for shift-click; a queued chunk keeps its old regen mark until done; no Nether totems, as the original; golem placer = custom_data {core, deco}, wand = custom_data {vis}. Spec follow-ups filed as issues for these can be closed at the pause. For the compare round: add outline attributes for the scenarios that have none (bore needs base; worktable charges wand, hoppers; candles; capacitor and core drops; firebat drops; infernal furnace breaking; plants' light; golem cores by infusion; nugget and quicksilver smelting bonus), and fix 'brings back a chest with its contents' and 'throws back items'. Unchecked: number keys on the altar's slots.

### 2026-12-28T02:43:03Z · @conductor

Second round of spec corrections (7 sections, marked 'second round'). Decisions: hand-placed leaves never decay (saplings A and B disagreed); research table works out its aspects on loading; thaumium sword does not block; notes = custom_data tcr list, cheat sheet = custom_data cheat_sheet. Outline text to correct at the compare round: 'hits harder than an iron sword'.

### 2026-12-28T03:00:55Z · @conductor

Compare round plan: 817 differences, nearly all naming inside facts. When thaumcraft-3-world-2 is in: (1) scratchpad align.py --go (backs up both folders to target/mound/contracts-before-align; keeps both writers' facts as facts.a and facts.b; no scenario touched); (2) one fresh test-smith settles the rest from the Java (arcane_worktable slots order, config defaults form, empty_space face, magic_mirror shape and faces, research_table facing, multiblocks of infernal_furnace, infusion_altar, research_table) plus tc3-contract-crucible-fix, wizard profession id, and the outline attributes named earlier; (3) contract-compare --merge, test-gaps; (4) close tc3-gate-contracts-merged, which releases 58 code tickets.

## Resolution

### 2026-12-28T03:26:13Z · @conductor

134 contract tickets done, 0 differences, merged (2,682 scenarios), test-gaps clean, two correction rounds. Left for step 4: 123 follow-ups filed there; placeholder findings outside warded stones and arcane door need a review.
