---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-4
labels:
- step:4
- mod:oxidized_shards
- role:parity-critic
closed: 2026-12-28
closed_by: parity-critic
---

# oxidized_shards: parity check b

Check mode, second half: the Rust and the content against the spec and the original's Java (assets/decompiled/soulshards). Every difference is a finding: file, line, what the Java does (class and method), what the port does.

Yours: soul shards (blank and typed, souls, tiers, names, tooltip, damage bar, no merging, creative stacks), collecting souls from kills (which player, which mobs, which slot, Soul Stealer's bonus, a blank shard becoming a typed one and where it goes, cage-made mobs giving none), absorbing a spawner, the vile sword, materials, every recipe (shape, counts, results, smelting), Soul Stealer (levels, weight, costs, items), the config file (keys, defaults, what each does), the creative tab, language names. Files: src/shard.rs, hooks/src/{lib,collection,settings,shard}.rs, content for those items, recipes, tags and loot tables, the matching contract files.

Look closely at:
- The contract files for materials, shard items, shard features, Soul Stealer and settings: the second writer had seen the first one's scenario names, so check their facts directly against the Java instead of trusting that two writers agreed.
- between_Tiers (default 200) is read by the shard only.
- Every hook checks its own namespace before it acts, and a kill by something other than a player counts as in the Java.

Decided already, not findings: deepslate iron and gold ore are accepted by the forge; the original's mob list is an extensible tag with 23 of today's types (Thaumcraft's 2 left out); one creative tab for all. Not in scope: the unregistered classes the spec lists, the NEI plugin.

## Resolution

### 2026-12-28T19:19:39Z · @parity-critic

Reported in the conductor's session. a: fail, 1 major (cage draws the special form), 8 minor; b: pass, 7 minor. Each finding is in an oxidized-shards-fix-* ticket or the spec (F6 today's furnace list, b4 drop position and b5 negative setting accepted).

## Comments

### 2026-12-28T19:20:17Z · @conductor

Closed by the conductor from the critic's report; the critic has no shell.
