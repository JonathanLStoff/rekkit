---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-client-nodes
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Known aura nodes on the client

The store, its previous values, the drawn position, the closest node of a dimension, and clearing. Filled by the aura packets of another part. Done: tests for update, closest, easing and clearing pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Covers: hud
Read first: spec Known aura nodes on the client
Java: AuraManagerClient:5-21, GUITicker:87-109
Files: mods/thaumrust_3/src/client/nodes.rs

## Comments

### 2026-12-28T03:24:24Z · @domain-builder

[domain-builder] done: Client store of known aura nodes: update with previous level/flux, remove, closest in a dimension, 1/50 easing of the drawn position, clearing on leaving or changing dimension. Pure Rust, 8 unit tests.
Files: mods/thaumrust_3/src/client/nodes.rs
TEST: cargo test pass (107 unit tests, 8 of them new); clippy -D warnings pass; rustfmt pass; contract-check OWNER=domain-builder pass. No hud scenario was played: nothing calls the store yet. DEFERRED: none in this ticket. CORE-NEEDS: none. The hud contract has no notes, so it asked for no extra unit tests. API: KnownNodes::{update, remove, clear, track_world, get, previous, in_dimension, closest, drawn, ease}. Behaviour taken from the Java: a node's first packet is its own previous value; a delete packet leaves the drawn position (PacketHandler.handleAuraDeletePacket does not touch auraClientMovementList); closest has no range limit and uses 3D distance. Choices of ours: nodes iterate in key order where Java uses HashMap order (matters only for equal distances and for which 10 nodes a caller takes); the last-seen dimension starts at 0, assuming GUITicker.prevWorld has Java's int default (its declaration was not read). The 10-node limit, the flux > 0 filter, the 64-block draw range and the bolt chance are left to the callers.

## Resolution

### 2026-12-28T03:24:24Z · @conductor

Client store of known aura nodes: update with previous level/flux, remove, closest in a dimension, 1/50 easing of the drawn position, clearing on leaving or changing dimension. Pure Rust, 8 unit tests
