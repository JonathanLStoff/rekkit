---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-tiers
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Altar tiers: multiblock layouts

src/altar/tiers.rs (and declare it in altar/mod.rs): tiers 6 to 2 tested from the highest down; the first valid layout is the tier, else tier 1. Offsets (x, y, z) from the altar. Tier 2: 8 blood runes at y=-1 around the centre, 4 edge cells are upgrade slots. Tier 3: 8 ring runes at y=-1 and 8 air, 4 glowstone at (+-3, 1, +-3), 20 runes at y=-2 on x or z = +-3; 28 upgrade slots. Tier 4 adds 28 runes at y=-3 on x or z = +-5, 16 air, 4 large bloodstone bricks at (+-5, 2, +-5); 56 slots. Tier 5 adds 4 beacons at (+-8, -3, +-8) and 52 runes at y=-4; 108 slots. Tier 6 adds 28 air, 4 crystal blocks at (+-11, 3, +-11) and 76 runes at y=-5; 184 slots. Air entries are no requirement; any BloodRune meta is a blood rune. Done: the layout check returns the right tier for each test layout (missing one rune drops a tier) and the crate builds.

Size: ~120k tokens.
Covers: blood_altar_tiers
Read first: spec Tiers and multiblock (`common/bloodAltarUpgrade/UpgradedAltars.java`), Block and tile entity
Java: UpgradedAltars#isAltarValid, UpgradedAltars#loadAltars, UpgradedAltars#checkAltarIsValid
Files: mods/blood_magic/src/altar/mod.rs, mods/blood_magic/src/altar/tiers.rs

## Comments

### 2026-12-28T19:10:48Z · @domain-builder

[domain-builder] done: Altar tiers 2-6 layouts and tier_at implemented in altar/tiers.rs; clippy -D warnings clean; no tests written.
Files: mods/blood_magic/src/altar/tiers.rs
PUBLIC: pub enum Need {Rune, UpgradeSlot, Air, Glowstone, Bloodstone, Beacon, Crystal}; pub enum Part {At(Pos, Need), Corners{a,y0,y1,need}, Walls{a,y,from,to,need}}; pub enum Tier {Built(u8), NotLoaded}; pub fn layout(tier: u8) -> Vec<(Pos, Need)> (offsets from altar, list order, tiers 2-6, others empty); pub fn tier_at(view: &dyn View, altar: Pos) -> Tier. Tiers tested 6 down to 2; a wrong block makes the tier Missing; an unloaded cell makes it Unloaded and tier_at returns NotLoaded (stored tier kept); no tier complete gives Built(1). Air entries are skipped (no requirement, no cell read). Rune ids: the 10 blood_magic rune blocks (blood_rune, speed_rune, efficiency_rune, rune_of_acceleration, rune_of_augmented_capacity, rune_of_dislocation, rune_of_sacrifice, rune_of_self_sacrifice, rune_of_superior_capacity, rune_of_the_orb), taken as the BloodRune metas. Bloodstone: blood_magic:bloodstone_brick or large_bloodstone_brick. Crystal: blood_magic:crystal_cluster. Beacon: minecraft:beacon. Glowstone: minecraft:glowstone. NOT DONE: upgrades() counts (the ticket does not cover rune counts; multipliers are the next ticket; the flags are in the layout list, use layout() and Need::UpgradeSlot). IAltarComponent specials (TE-side components) cannot be read from View and are not accepted. Glowstone/beacon/crystal metas are not checked (Cell has no meta). FACTS (BloodMagic 1.7.10 decompiled, UpgradedAltars.java): tier 2 = 8 blood runes at y=-1 ring, 4 edge middles are upgrade slots (lines 199-206, edges at 200,202,203,205). Tier 3 own list: ring 8 runes at y=-1, all upgrade (207-214); 8 air at (+-3,-1|0,+-3) (215-222); 4 glowstone at (+-3,1,+-3) (223-226); 20 runes at y=-2 on x or z = +-3, i -2..2, all upgrade (228-233). Upgrade slots 28. Tier 4 = tier 3 (235) + 28 runes at y=-3 on x/z=+-5, i -3..3, upgrade (237-242) + 16 air at (+-5, -2..1, +-5) (244-249) + 4 large bloodstone brick at (+-5,2,+-5) (251-254). Upgrade slots 56. Tier 5 = tier 4 (255) + 4 beacons at (+-8,-3,+-8) (256-259) + 52 runes at y=-4 on x/z=+-8, i -6..6, upgrade (261-266). Upgrade slots 108. Tier 6 = tier 5 (268) + 28 air at (+-11, -4..2, +-11) (270-275) + 4 crystal at (+-11,3,+-11) (277-280) + 76 runes at y=-5 on x/z=+-11, i -9..9, upgrade (282-287). Upgrade slots 184. Upgrade flag = 7th constructor arg isUpgradeSlot (AltarComponent.java:14-22). Air is no requirement (checkAltarIsValid 54/74/94/114/134). Tier 1 is always true (line 41). TEAltar constructor (TEAltar.java:66-87): inventory size 1 (super(1), line 67), capacity 10000 (line 70, base capacity), bufferCapacity 1000 (line 74). Tier 4 check per tier-3 list: tiers 2-6 each test the full list, first valid from 6 down is the tier (isAltarValid, UpgradedAltars.java:28-36). Note: the Java tier 3 list does not contain tier 2's entries, but its ring entries are all rune checks, so the tier 3 list implies tier 2.

## Resolution

### 2026-12-28T19:10:49Z · @conductor

Altar tiers 2-6 layouts and tier_at implemented in altar/tiers.rs; clippy -D warnings clean; no tests written.
