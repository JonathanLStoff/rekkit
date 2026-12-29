---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-player-jump-speed
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw006', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW008 and AW011: High Jump and Speed

High Jump lifts entities in the small box above the centre (motionY 1.5, 3.0 with aether at 10 per entity). Speed lifts entities within 2 blocks (vertical 1.2, or 0.6 with terrae). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW008 Ritual of the High Jump: activation 1000 LP, refresh 5 LP, crystal 1, period every tick. AW011 Ritual of Speed: activation 1000 LP, refresh 5 LP, crystal 1, period per master stone refresh; the interval is not in performEffect (not re.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW008, AW011; their scenarios pass at their levels.

Size: ~140k tokens.
Covers: ritual_high_jump, ritual_speed
Read first: spec Framework, AW008 Ritual of the High Jump (jumping), tier 1, AW011 Ritual of Speed (leap, `RitualEffectLeap`), tier 1
Java: RitualEffectJumping#performEffect, RitualEffectLeap#performEffect
Files: mods/blood_magic/src/ritual/player.rs
