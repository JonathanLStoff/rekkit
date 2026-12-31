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

# thaumrust_3: review the brain in a jar, warded jar's glue, candles, totem, nitor, the bore's shell and the hand mirror's use

# thaumrust_3: review the brain in a jar, warded jar's glue, candles, totem, nitor, the bore's shell and the hand mirror's use against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/brain_jar.rs, src/tallow_candle.rs, src/obsidian_totem.rs, src/nitor.rs, src/arcane_bore.rs, src/arcane_bore_base.rs, src/arcane_bore_screen.rs, src/warded_stone.rs with their glue under hooks/src/glue/blocks, and the hand mirror's use in hooks/src/glue/items/use_items.rs:290-371. target/fleet/progress/tc3-review-blocks.md has the notes of the reviewer before you.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:56:10Z · @parity-critic

[parity-critic] done: Compared the brain in a jar, warded jar, tallow candles, obsidian totem, nitor, warded stones, the arcane bore's shell (bore, base, screen) and the hand mirror's use with the Java. The numbers, timers, chances and state machines read match. 5 differences found: 2 medium, 3 low, all in how the blocks meet redstone, water, pistons, support and break particles.
Match, by reading the code: brain in a jar (pull, eating, 40 tick delay, 0 to min(xp,63) xp, sigh 5-30 s, twitches, wobble, xp and jar dropped), warded jar (capacity, drop, click taken, wobble), candle flame/smoke/support/shape, nitor wisps and sparkles, totem carving formula and the models of arrangements 0 and 4-9, warded stone names and order, bore placement, survival, power, wand turning, slots, box with a wand, screen text/colours/places, base turning, hand mirror link/open/break. Bore digging (arcane_bore_dig.rs) was not reviewed: outside this ticket. contract-check: 'thaumrust_3 matches its contract'; the contracts of the candle, nitor, bore and base say nothing about water, pistons or dust connections, so it cannot catch these. agent-gate NOT run: the conductor said to run no cargo. Nothing was tried in the game. From memory of 1.4.7, not from a file here (vanilla is not in the decompiled folder): agi.q is Material.circuits (no movement blocked, broken by pistons and fluids), and World#v is doesBlockHaveSolidTopSurface, false for glass, ice and glowstone. Not filed: the brain measures a player from the feet, where 1.4.7 used the local player's eye height, so its 6 block sight differs slightly in height. VERDICT: fail

## Resolution

### 2026-12-28T21:56:10Z · @conductor

Compared the brain in a jar, warded jar, tallow candles, obsidian totem, nitor, warded stones, the arcane bore's shell (bore, base, screen) and the hand mirror's use with the Java. The numbers, timers
