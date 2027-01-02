# tconstruct: other (armour and accessories, guide book, achievements, drops, config)

Source: decompiled 1.7.10 build 991 (1.8.8 build). Read in this pass: the travel armour pieces and their defence numbers, the travel wings, travel vest (in water), travel belt and gloves slots, the heart canister, the extra inventory's slot layout, the armour events (drops, mining speed, jump, slime fall, perfect dodge), the achievement triggers and their list (partly), the beginner book grant, and the play-changing config flags with their defaults. Not read (open, see below): the goggles' reveal and zoom code, the knapsack's inventory class, the key bindings, the glove climb, the health-row renderer, the guide book's page list, the remaining achievements, jerky and the diamond apple, and the armour model and texture code. Nothing here is a guess; open items are marked.

## Armour and accessories

Owned as outline entries and tickets by the items pass (travel pieces, knapsack, heart canister, armour core, gloves). This section records the behaviour read here, for those tickets to check against; no ids or tickets are repeated in this part.

Armour pieces (worn in the four armour slots): travel goggles (head), travel vest (chest), travel wings (chest), travel boots (feet). Each has durability 1035 and breaks, it does not vanish, as the original's tools do. Base defence and maximum defence (the defence the modifiers can raise it to): goggles head 0 / 4; vest chest 4 / 10; wings chest 4 / 10; legs 2 / 8 (no legs piece read); boots feet 2 / 6. Toughness: not read.

- Travel goggles: head piece. Its reveal and zoom behaviour is open (not read).
- Travel vest: in water the player's horizontal, rising and sinking speed is multiplied by 1.2 each tick, capped at 0.2 per axis. Only in the chest slot.
- Travel wings: chest slot. With the Feather Fall modifier the fall speed is capped (terminal velocity -0.4 + 0.08 per level, at most -0.05, and at most -0.8 while sneaking) and the fall is cut to 2.5 blocks of fall distance. Flying players are not held. Jumping adds 0.2 to the jump height while the wings are in the chest slot.
- Travel boots: feet slot. With the Slimy Soles modifier, fall distance and fall damage are divided by (1 + level).
- Travel belt: accepted only in the belt accessory slot (slot 3) of the extra inventory.
- Travel gloves: accepted only in the glove accessory slot (slot 1) of the extra inventory. Mining Speed modifier value v: break speed becomes (original + v/250) x (1 + v/1000). Glove climb trait: open.
- Knapsack: opens its own inventory screen. Slot layout and rules: open.
- Heart canister, three kinds by its damage value:
  - Red (1): eaten over 32 ticks, heals (1 + 1) x 10 = 20 health when eaten. Dropped by hostile mobs killed by a player, one in 200, only while the mob loot rule is on.
  - Green (2): right-click puts one into the heart accessory slot (slot 6, up to the item's stack limit, not read) and recalculates health. Each canister adds 2 to the health boost. Unit of the boost in health points: open, the health code was not read.
  - Boss canister (3): eaten over 32 ticks, heals (3 + 1) x 10 = 40 health. Dropped once by each boss mob (the ender dragon drops five), unless the mob's name is on the heart drop blacklist (config).
  - Kind 5: eaten like kinds 1 and 3, heals (5 + 1) x 10 = 60 health. Where it comes from: not read (open).
- Extra inventory screen (the armour screen, reached from the inventory's tab): accessory slots 0 to 6 laid out in three columns on the left and right of the armour, slots 4 to 6 limited to 10 each (the heart slots), and four copies of the worn armour slots. The player's normal inventory sits below. The screen's tabs and key bindings: open (not read).
- Health bar: a second row of hearts shows the bonus health from canisters (renderer read by name only: open).
- Perfect dodge: a chest piece with the Perfect Dodge modifier of level L cancels a projectile hit with chance L out of 10.

## Guide book (Manual)

The manual is the mod's guide book. Given once to each new player on first login when the Spawn beginner book option is on (default on). Its pages are of several kinds: material pages, modifier pages, tool pages, and casting pages (the casting page text keys exist). Which pages a book contains, and the full list: open (not read). Explained content (confirmed from the page keys read): how to cast metal, the material list, modifiers, and tool builds. Long text is not copied here.

## Achievements

Achievements are on unless the Enable Achievements option is off (default on). Triggers read:
- Tinkerer: crafting any tool at a tool forge or station.
- Prepared Fight: crafting a weapon.
- Pro Tinkerer: a tool with an extra durability type (the forge's extra modifier) is crafted at the tool forge.
- Enemy Slayer: a player kills a mob holding a weapon.
- Frying pan kills: drops from a mob killed with a frying pan that are cookable food get the frying pan tag (no achievement).
- Beginner, Pattern, Smeltery Maker, Dual Convenience: listed, triggers not read (open).

Tree positions: Beginner at the root; Pattern and Smeltery Maker below it; Tinkerer below Pattern; Prepared Fight and Pro Tinkerer below Tinkerer. The remaining achievement triggers: open.

## Events and drops

- Armour events: mobs killed by a player may drop a red heart canister (see above). Boss mobs drop boss canisters.
- Mining speed from the gloves and the jump boost from the wings are applied on the server and the client.
- Slime fall: boots with Slimy Soles reduce fall distance and damage.
- Perfect dodge: see above.
- Joining the world, the server sends the player's armour state to the client.

## Config options that change play (defaults)

- Keep hunger on death: on. Keep levels on death: on.
- Spawn beginner book: on.
- Enable Achievements: on.
- Enable-TCon-Capes: on (cosmetic capes).
- Add Village Generation: on. Enable the Tinkers Villager to trade for oreberries: on.
- Always cast TConstruct ingots: on (casting an ingot or block always gives a TConstruct item).
- Blue Slime spawn chance: 1 (0 disables natural spawns).
- Heart drop blacklist: a list of mob names with no default read (open).
- Armour module, world, tool, smeltery, mechworks, prayer and cropify module switches: each a yes/no, defaults not read (open).

Other options (ore densities, rarities and heights, bush generation): see the worldgen parts; not in this part.

## Other items and blocks in the armour package

- Jerky (food) and the diamond apple: named; effects not read (open).
- Armour pattern and the wood armour set: named (another part owns the pattern and its recipes); wood armour pieces are plain armour.

## Open questions

1. Goggles reveal and zoom behaviour; the zoom key and the key bindings.
2. Knapsack inventory class: slots and rules.
3. Glove climb trait behaviour.
4. Heart row renderer and the health unit of the green canister's boost.
5. Full guide book page list.
6. Remaining achievement triggers.
7. Toughness of each armour piece.
8. Decision: canister boost is recorded as 2 per canister in the spec's units until the health code is read.
