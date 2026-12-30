---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-5-extract
---

# rustbm: S-mine side face is blank in the original

blocks.png 104 is transparent; confirm the S-mine face index

## Comments

### 2026-12-28T09:57:45Z · @domain-builder

[domain-builder] done: Stepping on the S-mine does not prime it: BZhaDan has no method that takes an Entity, so no walk or collision prime exists. It primes only from placement, neighbour power or fire/lava, flint and steel, the detonator, or an explosion.
Fact, from `java-outline GREP=BZhaDan` over assets/decompiled/RustBM_Explosion_v1.0.6.168: 21 members, none with an Entity parameter. The entity-taking methods are onBlockPlacedBy (BZhaDan.java:61-88, EntityLiving placer) and nothing else; onEntityWalking and onEntityCollidedWithBlock do not exist. Prime paths: neighbour change BZhaDan.java:128-135 `if (blockId > 0 && amq.p[blockId].i() && par1World.B(x, y, z)) yinZha(..., 0); else if (blockId == amq.au.cm || blockId == amq.F.cm || blockId == amq.G.cm) yinZha(..., 2);`; explosion 148-153 cause 1; flint and steel 155-193. Box: BZhaDan.java:41-48 and 54-59 give 1x0.2x1 (y 0 to 0.2) for haoMa == 25 (ZhaPin.diLei). S-mine blast, ExDiLei.java:20-81: baoZhaQian (20-28) makes a world explosion of power 1.5 at the mine, then launches it upward (vertical speed 0.6 to 0.9, horizontal drift of +-0.125). doBaoZha (31-72) lowers the vertical speed by 0.03 a call and keeps going while callCount < 40 and the source's flag H is unset (H not verified as on-ground); from call 40 it fires a 5x5 volley of shrapnel arrows every second call (calls 40, 42 ... 58, ten volleys, 250 arrows), ends when callCount >= 60. proceduralInterval 1 (every tick). onYinZha (80-81) is empty. Contract conflict noted for the minecart bead: planning/mods/icbm.contract text says a cart primes on a powered TNT or rail block; the Java (EChe.java:75) checks the plain rail only (amq.aJ), so the TNT part is not in the original.

### 2026-12-28T10:01:14Z · @domain-builder

[domain-builder] partial: SMine blast written (ExDiLei: world explosion 1.5, launch and drift, ten 5x5 volleys from call 40, end at 60); wired into blast_of. Engine side open.
Files: mods/icbm/src/blasts/s_mine.rs, mods/icbm/src/blasts/mod.rs
TEST: cargo fmt; cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings: clean; cargo test -q --manifest-path mods/icbm/Cargo.toml: 71 passed. DEFERRED: the lit block's engine side (block id s_mine, 1x0.2x1 bounds, priming, drops, textures) and the mine's flying entity are open, glue not written. The mine's entity counter A (random add per call) and dead flag H are not read: the blast does not stop when the mine dies. CORE-NEEDS: none for this bead. The volley uses the shrapnel Spray (speed 0.5+0.7r, noise 0.0075), not the original's arrow numbers (1.5+0.7r, inaccuracy 2.0); accepted as shrapnel's shape per the brief.

## Resolution

### 2026-12-28T09:57:45Z · @conductor

Stepping on the S-mine does not prime it: BZhaDan has no method that takes an Entity, so no walk or collision prime exists. It primes only from placement, neighbour power or fire/lava, flint and steel

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
