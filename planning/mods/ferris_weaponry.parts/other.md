### Counts and what the mod lacks
Registered in the Java against outlined (`mod_WeaponMod#addWeapons`, `#registerWeapons`, `#<ctor>`): items 48 / 48, shaped recipes 48 / 48 (23 patterns, no smelting), entities 12 / 12, packet channels 3 / 3 plus one the client sends (`wpnmodCannon` with the look). Every name, icon, stack size, durability and recipe agrees with 6.1 and 7.
None registered: blocks, block entities, GUIs, HUD, keys, commands, tick handlers, creative tabs, fuels, dungeon loot, achievements, potion effects. The mod has **no structure gen, no biome gen, no ore gen, no mobs and no multiblocks**: the cannon and the dummy are plain entities, not mobs.

### Melee: hits, wear and blocking
`WM_ItemWeaponMod`, numbers in 2.1. For every weapon, guns included.
- **Hit**: first the push of 'Weapon knockback' when the row's strength is not 0, then the row's wear. The strength is 0.2 higher for gold. Reach is the player's own; no class changes it.
- **Wear**: a hit 1 (fire rod 2, flail and guns 0), a mined block 2 (spear, fire rod, flail and guns 0), also for a block that breaks at once: vanilla's `tool` component skips those, so the port adds them.
- **Right-click** raises a weapon that has no other use (battleaxe, fire rod, and spear and knife with throwing off): 1.2.5's sword block, half damage while held, for as long as wanted. In the port `minecraft:blocks_attacks`: no delay, every side, half the damage.
- No attack cooldown, no sweep. The port gives no attack speed modifier (the player's 4.0, so a full swing takes 5 ticks, less than the 10 ticks a target cannot be hurt again) and stays out of `#minecraft:swords`.
- **Enchanting**: 1.2.5's table offers nothing for them (none extends vanilla's sword, tool or bow class; from 1.2.5's rules, not read). The port gives no `enchantable` component. No weapon reads Infinity.
- All are held like a tool. Dynamite and the flail are drawn turned round in the hand, the halberd while it stabs.

### Melee: mining
- Spear, warhammer, fire rod, flail and guns are not tools for any block. Battleaxe: 1.5, on logs 3.0. Knife and halberd: 1.5, on cobweb ten times that, and they count as its right tool (it drops string).
- Warhammer: base 1.0 times wood 2, stone 3, iron 4, diamond 5, gold 2, on every block, and still not the right tool for any.

### Halberd stab mode
`WM_ItemHalberd#a(aan, xd, yw)`. Right-click switches it, silently. On: knockback * 0.6, damage * 1.2 cut to a whole number, mining speed / 1.5. Off: as before.

| Material | Damage off / on | Knockback off / on |
|---|---|---|
| wood | 5 / 6 | 0.6 / 0.36 |
| stone | 7 / 8 | 0.6 / 0.36 |
| iron | 9 / 10 | 0.6 / 0.36 |
| diamond | 11 / 13 | 0.6 / 0.36 |
| gold | 5 / 6 | 0.8 / 0.48 |

- On cobweb it is 10 while stabbing. The model turns round in the hand while it stabs.
- **Fix (shared state)**: the mode is a field of the item, so everyone's halberds of a material switch together. The port keeps it on the stack.

### Warhammer smash
`WM_ItemWarhammer#a(aan, xd, yw, int)`, `#superSmash`; server: `WM_WarhammerCharge`.
- Hold right-click (drawn as a bow); let go after 25 ticks or more ((t * t + 2t) / 4 above 1, t in seconds). Sooner does nothing. Not in water.
- It swings, and a 'Mod explosion' goes off at the player with power damage / 2: wood 2, stone 3, iron 4, diamond 5, gold 2. It breaks no block, lights no fire, shows only the small particles and spares the player who made it. Costs 4 durability.
- Then no warhammer of that player can be raised for 30 seconds (30000 ms of real time; the port counts 600 ticks, checked when the hold starts).
- **Fix (shared state)**: the client keeps the 30 seconds in a static for everyone in the game. The server's per-player class resets itself to "charged" after each smash, so only the client held the player back. The port holds it per player, on the server.
- The centre is the player's y less the eye height: near the head on a client, 1.6 below the feet on a server. The port uses the client's (single player's).

### Throwing spears, knives and javelins
- **Spear, knife** (`WM_ItemSpear`, `WM_ItemKnife#a(aan, xd, yw)`): right-click throws at once, no draw. `random.bow`, pitch 1 / (random * 0.4 + 0.8). The whole stack leaves the hand and flies with its wear. In creative it stays in the hand and the thrown one cannot be picked up. With `can-throw-spear` / `can-throw-knife` off, right-click blocks instead.
- **Javelin** (`WM_ItemJavelin`): hold (drawn as a bow), let go. Draw f = (t * t + 2t) / 3, t in seconds, at most 1 (20 ticks); below 0.1 (under 3 ticks) nothing. Speed is 1.1 * f. The same sound; one javelin is used, in creative too.
- **Javelin critical**: thrown off the ground and not in water, looking level or down while falling, or level or up while rising: f * 1.5 and the critical damage of the entity. In hand it hits for 1.

### Flail item
`WM_ItemFlail`. Right-click swings the arm, takes back a ball that is out, then throws a new one: `random.bow` at volume 0.5, pitch 0.4 / (random * 0.4 + 0.8), 1 durability. When that breaks the flail, no ball leaves.
- The icon is the handle without its ball (index 96) while the ball is out. The ball goes when the player holds another item.
- In hand it hits for 1, with no push and no wear.
- **Fix (shared state)**: ball, icon and "out" are fields of the item. The port asks the player's own ball (`is_out`).

### Reloading
`WM_ItemReloadable`, `WM_ReloadProgress`. Musket, bayonet musket, blunderbuss, crossbow, blowgun.
- **Not loaded**: holding right-click reloads in steps, each one use of the item: musket 2 steps of 20 ticks, blunderbuss and crossbow 1 of 20, blowgun 1 of 10. When a step's time runs out, the held button starts the next; one use more finishes it with its sound. So a musket is loaded about 48 ticks after the first click, a crossbow about 24, a blowgun about 14 (vanilla waits 4 ticks before it clicks again).
- Letting go in the middle of a step starts the reload over. While reloading the item is raised as if blocking, and does halve damage.
- **No ammunition**: the empty sound, nothing starts. Creative needs none.
- **Loaded**: the button must be let go once (no shot). Then hold to aim (as a bow) and let go to fire.
- One round is used when it fires, not when it loads. None left by then: unloaded, no sound. Creative uses none. Infinity does nothing.
- After a shot it is unloaded.
- **Fix (leak, shared state)**: progress hangs on the stack object in a static map (lost on a reload, never freed), and the length of a use is one field per gun kind. The port keeps loaded and step on the stack, so a loaded gun stays loaded through a save.

### Guns: musket, bayonet, blunderbuss
- **Aim** (musket, crossbow): f = min((t * t + 2t) / 3, 1) / 3 + 0.02, t the seconds aimed. Spread: musket 1 / f (50 at once, 2.83 after 20 ticks), crossbow 0.5 / f (25, 1.42). The blunderbuss has no aim: spread 15 always.
- **Wear**: musket and blunderbuss 4 a shot, so 250 lasts 63 shots. The shot that breaks it still flies, without sound, smoke or kick. The bayonet musket has 250 (twice the iron knife's 125), and stabs as an iron knife: 7 damage, 0.2 knockback, 1 a hit, 2 a block, cobweb not included.
- **Musket shot**: `random.explode` volume 3, pitch 1 / (random * 0.4 + 0.7), and thunder volume 3, pitch 1 / (random * 0.4 + 0.4). Pushes the player back 0.1, the view up 15 degrees; sneaking halves both. 3 smoke and 1 flame at the muzzle.
- **Blunderbuss shot**: `random.old_explode` volume 3, pitch 1 / (random * 0.4 + 1.0); back 0.2 (sneaking 0.1), up 25 degrees (sneaking 17.5); the same smoke. It takes one shot from the inventory for the ten pellets.
- **Muzzle**: from the eyes, x -sin(yaw + 23) * cos(pitch), y -sin(pitch) - 0.1, z cos(yaw + 23) * cos(pitch).
- **Reload sounds**: musket step 2 `note.hat` volume 2, pitch 0.4 to 0.8; done: `random.click`, pitch 1 / (random * 0.4 + 0.8), and a swing. Blunderbuss done: `random.door_close` volume 0.8 and a swing. Its pitch is 5 or more, beyond what the game plays: the port uses 2.0. Empty: `random.click`, pitch 1.25.

### Crossbow and blowgun
- **Crossbow**: loaded sound `random.click` volume 0.8, pitch 1 / (random * 0.4 + 0.4), a swing, icon 54 while loaded. Shot: `random.bow`, view up 8 degrees (sneaking 4), no push. No wear.
- **Blowgun**: starting to aim plays `random.breath`. f = (t * t + 2t) / 3, at most 1; the dart's speed is 1.5 * f. Shot: `random.bow` pitch 1 / (random * 0.2 + 0.5), one `explode` puff, no kick, no wear. Empty: that same sound.
- Under 3 ticks of aim the blowgun does not fire and stays loaded, but the dart is gone. **Bug, port right**: the port keeps the dart.
- Bolts and darts shot in creative cannot be picked up.
- **Fix (shared state)**: the loaded icon is a field of the item; the port draws it from the stack.

### Dynamite in the hand
`WM_ItemDynamite`. Right-click lights it: a fuse of 60 to 69 ticks, `random.fuse`. It smokes each tick. Right-click again throws one with the fuse that is left; creative uses one too.
- **It never explodes in the hand**: with 5 ticks left it goes out, `random.fizz`, pitch 1.2 / (random * 0.2 + 0.9), and nothing is lost.
- **Fix (shared state)**: "lit" is a field of the item, so anyone could throw another's, and it froze when the stack left the inventory. The port keeps fuse and lit on the player's stack; put down or moved to a chest, it is out. The stack of 64 is one lit stack.

### Fire rod
`WM_ItemFireRod`. A hit deals 1, sets the target alight for 12 to 14 seconds and breaks the rod (2 wear on a durability of 1). Held in the hand, head out of water: each tick 1 in 5 a flame and 1 in 5 a smoke at its tip (the muzzle formula with 27 degrees). It lights no block and gives no light.

### Placing the cannon and the dummy
`WM_ItemCannon#a(aan, xd, yw)`, `WM_ItemDummy#a(aan, xd, yw)`. Right-click looks 5 blocks ahead, water included. On a block it puts the entity in the middle of the block above (on a snow layer: in its place), the dummy with the player's yaw, and uses one unless creative. No sound. Nothing in reach: nothing happens.
- It does not look at the face or for room: a click on a wall's side puts it on top of the wall. Kept.

### Dispenser details
`mod_WeaponMod#dispenseEntity`, with the table of 2.20. Pitches: bow and fuse 1.2; bullet and shot as their guns; cannon `random.explode` 1 / (random * 0.8 + 0.9) and thunder 1 / (random * 0.4 + 0.6), both volume 8. One flame in front for the bullet, the shot and the ball.
- The cannon ball and gunpowder pair: the first slot with the other one loses 1, wherever it is, and one ball flies either way.
- **Fix (crash)**: 8 (Hazards): a weapon family that is off is skipped, not read.

### Settings in the port
A TOML file from `register_configs`, one table: a switch for each family (`spear`, `halberd`, `battleaxe`, `warhammer`, `knife`, `flail`, `javelin`, `musket`, `crossbow`, `blowgun`, `dynamite`, `firerod`, `cannon`, `blunderbuss`, `dummy`), `cannon-block-damage`, `dynamite-block-damage`, `can-throw-knife`, `can-throw-spear`; all true.
- What an off family takes along: musket: round, barrel, bayonet, and the stock unless the blunderbuss is on; knife: the bayonet; crossbow: bolt; blowgun: dart; blunderbuss: shot, barrel, and the stock unless the musket is on; cannon: ball.
- The original does not register an off family's items at all. The port keeps them registered, so no world loses a stack, but gives them no recipe, no place in the creative tab and no use.
- `firerod` was read but never written to the original's file. A missing block damage or throw key read as false, against its default: the port reads the default. The numeric ids are gone.

### Packets in the port
The client sends the look and the shot of its cannon (`wpnmodCannon`, yaw and pitch); the server sends the loading state (`wpnmodCannon`), the shot's effects (`wpnmodFireCann`) and the flail's item (`wpnmodFlail`). All of it is the cannon's and the flail's synced state and the rider's own input (entities pass): no packet of the port's own.
- **Fix (desync)**: the shot's smoke and sound reach every player near (Hazards).

### Item sounds
1.2.5 to now, beyond the list in 'Entities on Horizon': `random.click` block.lever.click, `random.fuse` entity.tnt.primed, `random.door_close` block.wooden_door.close. `random.old_explode` has no event in 26.4.1 that we know of: entity.generic.explode at the same pitch (Q-O3).

### Item questions
- **Q-O1** (with Q2, Q-E1), a person's call: vanilla 26.4.1 has `wooden_`, `stone_`, `iron_`, `golden_` and `diamond_spear` under the same names, and by our knowledge (not checked against its recipe files) the same diagonal grid with the same materials. Whichever recipe wins, the other spear cannot be crafted. Same names in one creative list, too.
- **Q-O2**, a person's call: vanilla's `crossbow` has the same name. The grids differ (vanilla: sticks, iron, string, tripwire hook; ours: bow, iron, planks), the ammunition too, so both can be crafted. Name clash only.
- **Q-O3**: the sound for `random.old_explode`.
- **Q-O4**: 1.2.5 had no attack cooldown. The port leaves the player's default speed (5 ticks a swing) instead of a modifier; say if it should be none.
- **Q-O5**: `hurt_enemy` does not tell of a hit on a player. The push and the fire rod's fire need another hook for players (`living_damage_post`, or `on_left_click_entity`): to try first.
