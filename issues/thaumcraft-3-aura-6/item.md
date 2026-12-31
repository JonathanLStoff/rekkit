---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aura-node
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects', '@thaumcraft-3-aura-3', '@thaumcraft-3-aura-4', '@thaumcraft-3-aura-5']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aura nodes: state, lookup, drawing and giving vis

Pure logic: the node (the aspect type is the one of the aspects module), the per-level store with its next key and chunk index, register, change (level, base, lock, flux, motion, clamped as the spec says), delete, neighbours, node nearby (with and without a type), nearest unlocked node in a range, draw vis (all or nothing, test only) and give vis to the lowest. A change takes effect at once; the original queued it. Loaded chunks are asked through a closure. Done: unit tests for each rule, a draw spread over two nodes and one refused included. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~140k tokens.
Covers: aura_nodes
Read first: spec Aura node engine, Aura storage
Java: AuraManager:259-333, AuraManager#getClosestAuraWithinRange, AuraManager#increaseLowestAura, AuraManager#increaseLowestAuraWithLimit, AuraManager#auraNearby
Files: mods/thaumrust_3/src/aura/node.rs

## Comments

### 2026-12-28T04:01:44Z · @domain-builder-pro

[domain-builder-pro] done: Aura node state, per-level store with next key and chunk index, lookups, and drawing and giving vis, with unit tests for each rule.
Files: mods/thaumrust_3/src/aura/node.rs
STATUS: done
FILES: mods/thaumrust_3/src/aura/node.rs
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (whole crate); cargo clippy --all-targets -D warnings: pass; rustfmt --check on the file: pass. No scenario was played (step 8).
FOR CALLERS: one AuraNodes per level (serde: next key + nodes; the chunk index is rebuilt on load). Nodes change only through change(key, &NodeChange). The `loaded` closure gets chunk coordinates, not block ones. register() takes an exact position, which the contract's `node add` command needs; register_at_block() adds 0.5 as the original's constructor does. draw_vis(pos, amount, doit, loaded); give_vis(pos, amount, limit, loaded), limit None = increaseLowestAura. within_base() is getAurasWithin (full base level) for the crystal capacitor and infused stones. neighbours() includes unloaded nodes, so the exchange must check AuraNode::chunk() itself. clear() is for remove_aura_nodes.
DIFFERENCES FROM THE JAVA: neighbours are worked out on each call by scanning the level's nodes, so a changed base counts at once; the original kept a list and remade it on a move. Chunks use floor division; the original truncated toward zero, which only shifts its coarse search window. Levels are i32, so they do not wrap at 32767. Keys count per level, as the spec says; the original counted over all dimensions.
KEPT FROM THE JAVA: is_nearby measures from half a block below the block's corner (px - x + 0.5).
CONTRACT NOTES COVERED: a draw of more than 1 that nodes can pay only in part, and pure and unstable types after a reload (serde round trip).
DEFERRED: none of this ticket.
CORE-NEEDS: none

## Resolution

### 2026-12-28T04:01:44Z · @conductor

Aura node state, per-level store with next key and chunk index, lookups, and drawing and giving vis, with unit tests for each rule.
