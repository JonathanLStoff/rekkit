# Equivalent Rust 2 (1.2.5): transmutation, philosopher's stone

Sources: `ItemPhilosopherStone` (ee/ItemPhilosopherStone.java), `EntityPhilosopherEssence` (ee/EntityPhilosopherEssence.java), `EEProxy` (EEProxy.java). Block names are the 1.2.5 letters from letters.json, with today's ids in brackets. Each group ends with its Class#method and the decompiled line range. Smoke is `largesmoke`, `nextInt(8) == 0` (1 in 8) at (x, y+1, z) on every matched block, even where nothing changes.

Notes on the setters: `world.g(x,y,z,id)` sets the id (meta 0); `world.b(x,y,z,id,meta)` sets id and meta; `world.d(x,y,z,id,meta)` sets meta and keeps the id (sapling); `world.f(x,y,z,meta)` sets meta only (tree rule). Names inferred from the argument lists; the 1.2.5 World class is not in the decompile.

## a. Block transmutation

### Entry (right click), ItemPhilosopherStone#a(aan,yw,xd,i,j,k,l), 204-262
- Server only: `EEProxy.isClient(world)` (= `world.F`, EEProxy#isClient 23-25) returns false on the client.
- Cooldown: nothing if `cooldown > 0`; else set to 10 ticks. The cooldown NBT short is shared with the air click and ticked down in ItemPhilosopherStone#a(aan,xd,nn,int,boolean) 15-21.
- Swing arm; sound `ee.sound.transmute` (volume 0.6, pitch 1.0).
- If the clicked block is pb.aS (snow layer, [minecraft:snow]) and side `l == 1` (top face), the target moves down one: `j--`.
- origin = block at the target. If origin is pb.J (oak log) or pb.K (oak leaves): tree rule (below). Otherwise the area rule (section b) with p = chargeLevel and mode = transmode.

### Which blocks in the area change, ItemPhilosopherStone#doTransmute 49-59
- If a block's id differs from the origin id: it changes only if the origin is dirt (pb.v) or grass (pb.u) and the block is also dirt or grass. Otherwise return.
- So an origin that is not dirt/grass changes only blocks with the same id (metadata is not compared, except where a branch tests it). A dirt or grass origin changes dirt and grass blocks only; all other blocks in the area are skipped.

### Result table, ItemPhilosopherStone#doTransmute 61-201 (first matching branch wins)
Sneak = `player.V()` (the player is sneaking; the 1.2.5 method name is not in letters.json).

| Source block (letter) | Meta | No sneak | Sneak |
|---|---|---|---|
| dirt pb.v [dirt], grass pb.u [grass_block] (group) | any | if the block above is pb.X meta 1 [short_grass], that block becomes pb.Y meta 0 [dead_bush]; this block becomes pb.E sand | pb.w cobblestone |
| netherrack pb.bb [netherrack] | any | pb.w cobblestone | pb.w cobblestone |
| cobblestone pb.w [cobblestone] | any | pb.t stone | if `world.t.d` (see note): netherrack pb.bb. Else: grass pb.u if the block above is air (id 0), else dirt pb.v |
| stone pb.t [stone] | any | pb.w cobblestone | grass pb.u if the block above is air, else dirt pb.v |
| sand pb.E [sand] | any | if the block above is pb.Y meta 0: that block becomes pb.X meta 1 and this becomes grass pb.u. Else if above is air: grass pb.u. Else: dirt pb.v | pb.w cobblestone |
| glass pb.M [glass] | any | nothing | pb.E sand |
| sandstone pb.Q [sandstone] | any | pb.F gravel | pb.F gravel |
| gravel pb.F [gravel] | any | pb.Q sandstone | pb.Q sandstone |
| dead bush pb.Y [dead_bush] | meta 0 only | pb.X meta 1 [short_grass]; the block below (y-1) becomes grass pb.u (no test on it) | same |
| short grass pb.X [short_grass] | meta 1 only | pb.Y meta 0 [dead_bush]; the block below becomes sand pb.E (no test) | same |
| oak sapling pb.y [oak_sapling] | any | id kept; meta becomes 0 if (meta & 3) == 2, else 1. So meta 0 -> 1, 1 -> 1, 2 -> 0, 3 -> 1 | same |
| carved pumpkin pb.ba [carved_pumpkin] | any | melon pb.br [melon_block] | same |
| melon pb.br [melon_block] | any | carved pumpkin pb.ba | same |
| poppy qk.ae [poppy] | any | dandelion qk.ad [dandelion] | same |
| dandelion qk.ad [dandelion] | any | poppy qk.ae | same |
| red mushroom qk.ag [red_mushroom] | any | brown mushroom qk.af [brown_mushroom] | same |
| brown mushroom qk.af [brown_mushroom] | any | red mushroom qk.ag | same |
| anything else | | no change | no change |

Notes on the table:
- Dead bush and short grass branches test meta; a dead bush with meta other than 0, or short grass with meta other than 1, falls through to no change.
- The sand branch without sneak tests the block above before the air test, so a dead bush (meta 0) above sand is turned into short grass (meta 1).
- The group branch (dirt/grass origin) without sneak does not change the block below; it changes only the block above (short grass meta 1 -> dead bush meta 0) and itself (to sand).
- The `world.t.d` flag: ItemPhilosopherStone#doTransmute 80 tests it before the sneak test, so with the flag set cobblestone becomes netherrack whether or not the player sneaks. `world.t.d` is not identified in the facts (the 1.2.5 World field `t` is not in letters.json); given the result it is almost certainly the Nether check. Unconfirmed.
- Sneak is read by `player.V()`; the mapping of sneak to the cobblestone/sand/grass branches is as written.

### Tree rule, ItemPhilosopherStone#doTreeTransmute 264-292 and doTreeSearch 294-312
- Origin pb.J (oak log) or pb.K (oak leaves). Charge and mode are ignored.
- Only the clicked block changes. Its meta & 3 is read: 0 -> 1, 1 -> 2, 2 -> 0, 3 -> 0. The whole meta is then set to that value (other meta bits are lost).
- The neighbour search only tests offset (0,0,0), i.e. the same block, whose meta no longer matches the old value, so it stops. Nothing else changes.

### Air click, ItemPhilosopherStone#a(aan,xd,yw) 314-383 (no block clicked, ray trace of 5 blocks)
- Server only; cooldown 10 (shared with the right click).
- Ray trace length 5.0 from the eyes. Nothing if it does not hit a block. The hit block's material must be `acn.g` or `acn.h`, else nothing (350).
- Cube of half-size p = chargeLevel around the hit block (x, y, z each -p..p). Only blocks with the same material as the hit block are changed.
  - Material `acn.g` (water-like; name not confirmed, the result is ice): if the block above is air, set to ice pb.aT [ice]. Any meta.
  - Material `acn.h` (lava-like; name not confirmed, the result is obsidian): if meta is 0 and the block above is air, set to obsidian pb.ap [obsidian].
- Smoke 1 in 8 on each changed block.

### Toggle (mode), ItemPhilosopherStone#doToggle 386-388, changeMode 398-406, getMode 390-392
- transmode is an NBT int, default 0. Cycle 0 -> 1 -> 2 -> 0.
- Chat (player.b): "Philosopher Stone transmuting in a cube." for mode 0, "in a line." for 1, "in a panel." for 2 (the message shows the new mode).

### Other keys
- Left click: ItemPhilosopherStone#doLeftClick 46-47: empty.
- Alternate (doAlternate 41-43 -> doExtra 10-12): opens GUI PORT_CRAFTING (the portable crafting window). Not read further.
- Release (doRelease 32-38): swing arm; sound ee.sound.transmute (0.6, 1.0); on the server spawns EntityPhilosopherEssence with chargeLevel (section c).
- No EMC is taken by the stone (no EMC call in ItemPhilosopherStone).

## b. Area by charge level and transmode

Charge p = chargeLevel (0-4), NBT short "chargeLevel" (ItemEECharged#chargeLevel 281-283); ItemPhilosopherStone ctor 6-8 calls `super(i, 4)`, so maxCharge is 4. Transmode from getMode (above). Area loops: ItemPhilosopherStone#a(aan,yw,xd,i,j,k,l) 224-256, offsets are from the target (i,j,k) after the snow adjustment.

Side `l` is the clicked face (0 = bottom -Y, 1 = top +Y, 2 = north -Z, 3 = south +Z, 4 = west -X, 5 = east +X). The depth direction is the one into the block, as the loops give it:
- side 0: depth +Y (y offset 0..); side 1: depth -Y (y offset ..0)
- side 2: depth +Z; side 3: depth -Z
- side 4: depth +X; side 5: depth -X
The two lateral axes run -p..+p unless stated.

Mode 0, cube (transmode 0): lateral -p..p on both lateral axes; depth offsets 0..2p (2p+1 layers, the target is the first layer).
- Size (2p+1)^3: charge 0 = 1; 1 = 27; 2 = 125; 3 = 343; 4 = 729.

Mode 1, line (transmode 1): lateral -1..1 (3 x 3); depth offsets 0..p*p.
- Size 9 x (p*p + 1): charge 0 = 9 (3x3x1); 1 = 18 (3x3x2); 2 = 45 (3x3x5); 3 = 90 (3x3x10); 4 = 153 (3x3x17).

Mode 2, panel (transmode 2): one layer, no depth; both lateral axes -p..p.
- Size (2p+1)^2: charge 0 = 1; 1 = 9; 2 = 25; 3 = 49; 4 = 81.

Each block in the area goes through section a's origin filter and table. The origin is the block at the target; the origin itself is in the area (offset 0).

The tree rule (oak log/leaves origin) ignores charge and mode.

## c. Philosopher's essence mobs, EntityPhilosopherEssence#transmuteMob 188-264

Entry: the essence hits an entity (EntityPhilosopherEssence#J_ 73-186 calls transmuteMob). `chance = world.r.nextInt(100)` is rolled once per hit, before anything else.

Checked against items_misc.md (Philosopher's essence section): the mob bands and classes there match the Java in every band (neutral 191-213, hostile flag false 215-231, hostile flag true 232-239). The list is complete. Corrections and additions:
1. Golem cost is integer division, not a rounded fraction. In Java: `ironGolemEMC = 4*EMC(pb.ai) + EMC(pb.ba)`, `snowGolemEMC = 2*EMC(pb.aS) + EMC(pb.ba)`, `glowstoneRequired = Math.round((ironGolemEMC - snowGolemEMC) / EMC(yr.aT))`, and both operands are int, so the division truncates before Math.round (244-248). Values from emc.json: pb.ai iron_block 2304, pb.ba carved_pumpkin 144, yr.aT glowstone_dust 384; pb.aS (snow layer) has no emc.json entry, so it reads 0. Iron golem: (9216 + 144) - (0 + 144) = 9216; 9216 / 384 = 24 glowstone. The snow golem has no band in transmuteMob; only the iron golem path uses this cost.
2. Class `q` (neutral) always becomes class `tl` (iron golem path, 192-193), whatever the roll. Class `tl` gets nothing (194).
3. If `ConsumeGlowstone(glowstoneRequired, true)` fails, nothing happens: the entity is not replaced and the original is not removed (251).
4. On success (252-261): the new entity is placed at the old entity's position; the old entity is removed (`entity.A()`, setDead); sound `ee.sound.transmute` at the new entity, pitch 1.2 / (rand*0.2 + 0.9), volume 1.0; the new entity is spawned; 4 `largesmoke` at the new entity's position.
5. Sheep band (<90): colour set to `nextInt(16)` (205). Slime band (<75): size 1 << nextInt(3) (226): 1, 2 or 4.
6. The hostile split uses the same flag as the cobblestone branch in section a (`this.k.t.d` here, `world.t.d` in doTransmute). Items_misc calls it a peaceful-world check; it is not a difficulty test as far as the code shows. The flag is the same one that decides cobblestone -> netherrack, so it is most likely the Nether check. Unconfirmed.
7. Mob identities: NOT READ (the 1.2.5 entity classes are not in the decompile), except `cu`, which is the sheep: ItemDarkShears reads its wool colour `((cu)entity).t()`, and transmuteMob sets its colour with `c_`.

Neutral bands (chance in order; a band is skipped if the entity is already that class, and the chain falls through): <10 yo; <30 rd; <50 un; <70 qr; <90 cu (sheep); <94 ed; <97 of; <100 uo.
Hostile, flag false: <15 yd; <30 xr; <45 cb; <60 ajg; <75 aja (slime); <90 jg; <100 fn.
Hostile, flag true: <50 alt; <80 ui; <95 aic; <100 adg.
Other entities: no change.

## Corrections to items.md (lines 97-186)
- The cobblestone branch is `world.t.d` (checked first, no sneak test), not "client". Client code is `world.F` via EEProxy#isClient.
- The smoke is not "not on every branch": every matched block rolls it.
- The sapling meta is not a two-state toggle: 1 stays 1 (see section a).
- The tree rule sets the whole meta (other bits lost), and the snow adjustment applies only when the clicked block is snow and side is 1.
- Air click uses the hit block's material for the whole cube, and its cube radius is chargeLevel (not a fixed radius).
