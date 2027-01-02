# Porting at scale: which model does what

For a whole mod, or several, that a person asks to have ported with subagents, in a tool that can choose a subagent's model (Claude Code: the Agent tool's `model`). In any other tool every role stays on the model the tool is on, and the steps below hold without the model names.

The rule behind it: **Haiku for the bulk, Opus where a mistake is likely or gets copied.** The person asking for a port at scale has chosen this split; another choice of theirs wins.

| Work | Model | How many at once |
|---|---|---|
| Lead (the conductor) | Opus | one, a fresh context for each large step |
| Outline, difficulty, groups and their order (step 1) | Opus | 1 or 2 |
| Contracts, facts and scenarios (step 2) | by difficulty, below | Haiku: `REKKIT_MAX_SUBAGENTS`, 2 unless the person set more on this machine |
| Code (step 3) and every fix | Opus | 1 or 2, on files that do not overlap |

## Budget

The guard stops a subagent at 200k of context, 500k billed or 60 turns. Opus agents that write and play code get much more: before step 3 have the machine's `.claude/settings.local.json` (never committed) set, under `env`, `REKKIT_TASK_TOKENS` 500000, `REKKIT_TASK_BILLED` 3000000, `REKKIT_TASK_TURNS` 250 and `CLAUDE_CODE_AUTO_COMPACT_WINDOW` 400000: the lead and its agents then compact a little below 400k, and the 500k stop is only a backstop. A running session takes the change at once; name the budget in the prompt, because the brief prints the default when the setting is missing. Raising it needs the person's word: a port at scale by this page has it, on a model whose window holds it (Opus: 1M).

## Difficulty

The spec-writer gives each block, item, entity and multiblock of the outline a `difficulty`; an entry without one is `ordinary`.

| `difficulty` | What | Who writes the contract |
|---|---|---|
| `simple` | materials, items with no behaviour, plain blocks | one Haiku writer in `<id>.contract/`, no second copy; the checks do the rest |
| `ordinary` | everything else | two Haiku writers who do not see each other's work, the second of them the facts alone; a third Haiku settles the differences from the Java |
| `hard` | creatures, whatever follows its player, screens, enchantments, anything random, and every name whose scenarios need a hit, a click, exact ticks or a dropped item (redstone, trophies, sponges failed most) | two Haiku drafts, then one Opus `test-smith` settles the differences and checks every fact and scenario against the Java, also where the drafts agree |

In doubt take the harder one. `make fleet-tickets` and `make contract-compare` read the field: they want one writer for `simple`, and for what has only level 1 attributes, and two for the rest.

## Step 1: groups before writers

One Opus agent sorts all names into groups that share code, orders the groups in waves (a group starts when every group it needs is closed) and settles the questions that several groups share. It writes `planning/mods/<id>.groups.md`: groups, waves, numbered decisions. Done when every outline id is in exactly one group and `make fleet-tickets MOD=<id> CHECK=1` is clean.

## Step 2: a sample first

1. Write one contract of each group. An Opus agent checks these against the Java, and `scripts/qa/try.py` or the dry run shows that the engine accepts their steps.
2. Put each mistake that can repeat into one page, `planning/mods/<id>.steps.md`, and name that page in every later writer's prompt. Known repeaters: whole ids in every `expect_*` step (`<id>:<name>`), survival mode for what is used up, a relog for what follows its player, flat contract files named after the id, a `damage` step that heals again right after the hit (hit with a command instead).
3. Write the rest, a few names of one group per agent.

## Step 3: code

1. Write `planning/mods/<id>.build.md`, one page of rules for the coding agents (`planning/mods/openblocks.build.md` is the pattern), so that a prompt holds only the beads, their roles and the files the agent owns.
2. Give an agent a run of related blocks, each with data and code, in order, one finished and played before the next. Under the default budget that is one or two blocks: six beads ran out with nothing proven. Under the larger one five to seven, and it writes its reports while 500k are left. It leaves its corrected scenarios in one file for the lead to merge. It plays its own scenarios before it reports, and says of each failure whether the code or the scenario is wrong.
3. Format each file when it is written, one file at a time. The stop gate checks the files an agent wrote with the file tools; a build or test that fails in another agent's file is reported, never waited for more than once.
4. The lead checks the result, commits it, then starts the next beads of the wave.

## Step 4: independent reviews

When the code is done, before the recheck: read-only Opus agents who wrote none of it compare it with the Java, one for about 15,000 lines, and one more for what the others did not open and for the repairs. On OpenBlocks five of them cost USD 27 and found a blocker and ten major mistakes that 1,340 passing scenarios had not shown. The lead checks each main finding in the Java before it goes into a brief: two of its briefs were wrong because it had not.

## The lead

- Rereading a long conversation was the largest single cost. End each large step (outline, contracts, each wave of code) with everything committed and a note on the epic, then go on in a fresh context: `/compact`, or a new session on `make fleet-resume MOD=<id>` when the person starts one.
- When every report of an agent is filed and it still runs ten minutes later, read the end of its log: it is stuck, not working. A follow-up that names something blocking an agent is done before anything else.
- Agents fix routine faults themselves and report in a few lines; findings go in their report file.
- Log every proven mistake with who made it and where it was found, in `planning/mods/<id>.mistakes.md`. A kind of block that fails often in the game becomes `hard` here; one that never fails moves down.

## Where the split comes from

OpenBlocks (`planning/mods/openblocks.mistakes.md`), 90 contracts, list prices: about USD 0.25 each by Haiku in pairs, 0.74 by Opus (two runs only). The whole port cost about USD 700: contracts 29, code 423, lead 160, reviews with their repairs 71. 35% of Haiku's scenarios (231 of 654 counted) did not work as written when the game first played them, though the code was right; its facts mostly held. So take a contract's facts from Haiku, and let the coding agent expect to mend a third of the steps.
