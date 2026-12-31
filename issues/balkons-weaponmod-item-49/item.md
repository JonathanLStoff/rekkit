---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-rules
- mod:balkons_weaponmod
- role:domain-builder
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-entity', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Item rules in the domain crate

Pure Rust, no engine types, random numbers from rekkit_core's XorShift64. weapons.rs: rows and materials to damage, durability, knockback, wear, mining speed, stab values, smash power and rest. reload.rs: the state machine (unloaded, step n, loaded, held since loading) with its inputs press, step over, release, and what each gives (sound, use length, shot). draw.rs: the three draw curves, spread, javelin critical, dynamite's fuse in the hand. settings.rs: the switches, defaults, which item each family takes along, parsing. dispense.rs: the table and the ball and powder pair. lib.rs only gets the mod lines. Done: the crate builds and the numbers match the spec.

Size: ~150k tokens.
Covers: weapon_stats, reloading, settings
Read first: spec 2.1 Weapon stats and melee hits, Reloading, Guns: musket, bayonet, blunderbuss, Halberd stab mode, Warhammer smash, Settings in the port, 2.20 Dispensers fire ammunition, Dynamite in the hand
Files: mods/balkons_weaponmod/src/weapons.rs, mods/balkons_weaponmod/src/reload.rs, mods/balkons_weaponmod/src/draw.rs, mods/balkons_weaponmod/src/settings.rs, mods/balkons_weaponmod/src/dispense.rs, mods/balkons_weaponmod/src/lib.rs

## Comments

### 2026-12-30T07:49:59Z · @domain-builder

[domain-builder] done: Item rules added to the domain crate: weapons, reload, draw, settings and dispense, checked against all 38 weapon contracts.
Files: mods/balkons_weaponmod/src/weapons.rs, mods/balkons_weaponmod/src/reload.rs, mods/balkons_weaponmod/src/draw.rs, mods/balkons_weaponmod/src/settings.rs, mods/balkons_weaponmod/src/dispense.rs, mods/balkons_weaponmod/src/lib.rs
Public interface (crate ferris_weaponry). Ids are full ids ("ferris_weaponry:x").
weapons: enum Material{Wood,Stone,Iron,Diamond,Gold} (ALL, prefix(), damage()->u32, uses()->u32); enum Row; enum Target{Log,Cobweb,Other}; struct Weapon{row,material}: of(id:&str)->Option<Self>, durability()->Option<u32>, damage(stabbing:bool)->u32, knockback(stabbing:bool)->Option<f64> (None: leave the usual push), hit_wear()->u32, block_wear()->u32, mining_speed(Target, stabbing:bool)->f64, right_tool_for(Target)->bool, smash_power()->Option<f64>.
weapons: push(strength:f64, attacker:V3, target:V3)->V3 (the target's new motion); fire_rod_burn_ticks(&mut XorShift64)->u32; ahead(eye:V3,(yaw,pitch),angle:f64)->V3 (muzzle with reload::MUZZLE_ANGLE, after the kick; fire rod tip with FIRE_ROD_TIP_ANGLE, one in FIRE_ROD_TIP_ONE_IN); struct SmashRest{ticks:u32} per player, save it: can_raise()->bool, tick(), release(&mut self, Weapon, held:u32, in_water:bool)->Option<f64> (blast power at the eyes, then SMASH_WEAR=4).
draw: draw(held:u32)->f64; LEAST_DRAW; javelin(held:u32, airborne:bool, in_water:bool, pitch:f64, motion_y:f64)->Option<JavelinThrow{draw,critical}> (draw goes to Shot::thrown, critical to Shot.critical); throw_sound(Kind,&mut rng)->Option<Sound> (spear, knife, javelin, flail); click_dynamite(lit:Option<u32>,&mut rng)->DynamiteClick{Lit{fuse,sound},Thrown(Fuse)}; burn_in_hand(left:u32,&mut rng)->HeldFuse{Burns(u32),GoesOut(Sound)}.
reload: enum Gun: of(id)->Option<Self>, ammo()->&'static str, kind()->Kind, projectiles()->u32, steps(), step_ticks(), shot_wear()->u32, kick(sneaking:bool)->Kick{back,up}, shot_sounds(&mut rng)->Vec<Sound>, empty_sound(&mut rng)->Sound; HOLD_TICKS=72000.
reload: enum Reload{Steps(u32),Held,Ready} on the stack: press(&mut self,Gun,has_ammo:bool,&mut rng)->Press{Empty(Sound),Step{ticks,sound},Loaded(Sound),Aim(Option<Sound>)}, step_over(&mut self,Gun) when a step's use runs out, release(&mut self,Gun,held:u32,has_ammo:bool)->Option<f64> (Some(draw): shoot, use one round), put_away(&mut self) on a slot change or save, is_loaded(), blocks_attacks(), code()->u32, from_code(Gun,u32)->Self. has_ammo is true in creative. After Loaded and Aim start a use of HOLD_TICKS; Loaded also swings. Shots, sounds and kick: skip sound, smoke and kick if the wear broke the gun.
settings: TABLE, TEXT (the default file), enum Switch (19, key(), ALL); struct Settings: default(), parse(&str)->(Settings,Vec<String> problems), on(Switch)->bool, set(Switch,bool), item_on(id)->bool, throws_spears(), throws_knives().
dispense: Dispense::of(id:&str, slots: impl IntoIterator<Item=(usize,&str)>, &Settings)->Option<Dispense{kind,also_uses:Option<usize>}> (None: drop as usual), shots(self,pos:V3,facing:rekkit_core::side::Direction,&mut rng)->Vec<Shot>, sounds(self,&mut rng)->Vec<Sound>, flame()->bool. Dynamite's fuse is flight::Fuse::dispensed.

Decisions: a step counts when its time is over, not at its click, so changing slots cannot skip it. A click on a reloading gun without ammunition starts the reload over. A blowgun tap keeps the dart and the load. The smash rest counts down in ticks held per player and is refused on release too. The 'Bayonet' row is the iron knife's with durability 250 and no cobweb rule. The javelin in creative is used up (contract javelin). The settings are read by a small line reader, not the toml crate: only true/false keys in [weaponmod] (or weaponmod.key at the top), so no Cargo.toml or lock change.
24a against contracts: no disagreement found in these rules.
Not in this crate: which stack a round comes from (held first, then the first matching) and particle counts (musket and blunderbuss 3 smoke 1 flame, blowgun 1 explode puff), both the hooks' work.
Checks: domain clippy -D warnings clean; contract-check OK; a scratch run compared durability and damage of all 38 weapon contracts, no difference. No unit tests written and no suite run, as told. Hooks crate clippy still clean.
The older files in src/ (cannon, dummy, flight, hits, tether, lib) still carry doc comments; the new ones have none.

## Resolution

### 2026-12-30T07:49:59Z · @conductor

Item rules added to the domain crate: weapons, reload, draw, settings and dispense, checked against all 38 weapon contracts.
