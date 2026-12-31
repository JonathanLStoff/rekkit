---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-antimatter-red-matter
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-blast-entity', '@icbm-blast-core']
closed: 2026-12-28
---

# rustbm: Antimatter and red matter blasts

Antimatter clears a cube in one tick; red matter removes up to 6 blocks a tick from the inside out and pushes entities, with the 15 percent end. Done: level 3 scenarios for blast_antimatter and blast_red_matter pass; the red matter end condition matches the Java.

Size: ~190k tokens.
Covers: blast_antimatter, blast_red_matter
Read first: spec blasts_big: antimatter blast, blasts_big: red matter blast
Java: ExFanWuSu#doBaoZha, ExFanWuSu#baoZhaQian, ExHongSu#doBaoZha, ExHongSu#baoZhaQian, ZhaPin#doDamageEntities
Files: mods/icbm/src/blasts/antimatter.rs, mods/icbm/src/blasts/red_matter.rs

## Comments

### 2026-12-28T09:42:20Z · @domain-builder-pro

[domain-builder-pro] partial: Antimatter (ExFanWuSu) clears the R=40 sphere on call 1 with a saved cursor, hurts at start and end. Red matter (ExHongSu) takes up to 6 blocks a call from the inside out, pulls bodies in the box, hits bodies within 4, plays its sound. Red matter does not end yet (15 percent end deferred), and the rise and flying blocks are deferred.
Files: mods/icbm/src/blasts/antimatter.rs, mods/icbm/src/blasts/red_matter.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml -> 28 passed (includes antimatter clear count and red matter six-block first call). CLIPPY: cargo clippy -q --all-targets -D warnings -> clean. FMT: cargo fmt run. DEFERRED antimatter: the 5-block rise (explosionSource.u += 5) needs an Act that moves the blast centre; the clear stays at the start centre. DEFERRED antimatter: the clear spans ticks under the cell budget (Pause), the original does it in one tick; the result is the same. DEFERRED red matter: 20 percent flying block (EFeiBlock) is replaced by a plain removal, because Act::Lift needs the block's motion and gravity, which the brief does not give. DEFERRED red matter: fall distance reset for living bodies within 4 (no Act). DEFERRED red matter: primed blasts (EZhaPin: sound, 15 percent end that returns false) and grenades (EZhaDan: explode) have no Class, so they are discarded as other; the 15 percent end is missing, so the blast does not end by itself in this port (Java returns true each call until that event or endExplosion). DECISIONS: Set air for removals (setBlockWithNotify, no callback); bedrock and obsidian compared by id; hurt uses destroy_items true (4-argument form). Explosion at start is Act::Explode power 5, fire true.
