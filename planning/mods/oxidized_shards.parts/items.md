### Materials
Plain items: stack 64, no use, no tooltip, no glint. Sprites on `soulshards-i.png` (256 x 256, 16-pixel cells): 1, 3, 18, 34. All were in the Materials tab but vile dust, which was in none.

### Blank soul shard
Sprite 0, stack 64, Miscellaneous tab. No use of its own: right-clicking a cage or a spawner does nothing. It turns into a soul shard by a kill ("Soul collection in detail").

### Soul shard
Stack 1, `max_damage` 1024, sprite 0 in every state: the same picture as the blank one, no overlay, no glint.
- **Data**: souls = 1024 - damage. The original's tags `mobtype`, `mobname`, `specialmob` become `minecraft:custom_data{mobtype: "minecraft:skeleton", specialmob: 1b}`. No `mobname`: the name comes from the type. A wither skeleton is `minecraft:skeleton` with the flag, a zombie villager `minecraft:zombie` with the flag; every other mob is its own type without it. A shard without `mobtype` is untyped.
- **Test stack**: a pig shard of tier 3 is `oxidized_shards:soul_shard[damage=768,custom_data={mobtype:"minecraft:pig"}]`.
- **A plain one** (`/give`, damage 0) is untyped with 1024 souls, tier 5. Its first kill gives it a type; it stays full.
- **Tooltip** (`#a(ur, qx, List, boolean)`), grey, in this order: the mob's name if typed ("Wither Skeleton", "Zombie Villager" with the flag); `Tier: n` always; `Killed: n` if there are souls. The original's log formula gives exactly the table of 2.3 for all of 1 to 1024.
- **Bar**: the vanilla damage bar. Nearly empty and red at 1 soul, longer and greener with souls, none at 1024.
- **Creative search**: today's search does not find a shard by its tier or kills (the original's read the tooltip): Horizon leaves an item part's lines out of the search (`horizon-search-parts`).
- **Two shards combine in an anvil only.** `canRepair = false` stops the crafting grid (and today's grindstone): `is_combine_repairable` and `can_grindstone_repair` answer false. 1.4.7's anvil did not ask it, and today's does not either: it adds the souls of both and 122 (12% of 1024), at most 1024, and keeps the left shard's mob whatever the right one holds. Kept: `planning/classic-bug-policy.md` 17 ("anvil-combining shards: leave like original"). The port does nothing to the anvil; vanilla's own rule gives this. Renaming works. The shard is in no enchantable tag.
- **Not ported**: (a shard left in the grid with one soul less). No recipe uses a shard.

### Souls by mob
<<<<<<< HEAD
static initialiser, 21 vanilla mobs and 2 of Thaumcraft's. Settles Q2: the list of 2.2 is right. `pk` is the wolf: Twilight Forust's in the same pack extends it. In the same way `pd` is the pig , `pe` the sheep, `oz` the cow, `qg` the ghast, `qo` the slime, `qp` the spider, `qn` the skeleton, `qr` the zombie, `qa` the blaze. The rest are fixed by the alphabetical order between those.
=======
static initialiser, 21 vanilla mobs and 2 of Thaumcraft's. Settles Q2: the list of 2.2 is right. `pk` is the wolf: Twilight Forest's in the same pack extends it. In the same way `pd` is the pig , `pe` the sheep, `oz` the cow, `qg` the ghast, `qo` the slime, `qp` the spider, `qn` the skeleton, `qr` the zombie, `qa` the blaze. The rest are fixed by the alphabetical order between those.
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

Three entity type tags of `oxidized_shards`:

| Tag | Holds |
|---|---|
| `home_nether` | blaze, ghast, zombified_piglin, magma_cube, wither_skeleton |
| `home_end` | enderman |
| `gives_souls` | `#oxidized_shards:home_nether`, `#oxidized_shards:home_end`, cave_spider, silverfish, skeleton, spider, slime, zombie, zombie_villager, creeper, witch, sheep, cow, mooshroom, chicken, bat, ocelot, wolf, pig |

- **Home** below tier 4: `home_nether` only in the Nether, `home_end` only in the End, any other of `gives_souls` in every dimension but those two (other mods' too). A mob not in `gives_souls` has no home. A shard's tag lookup uses the special form's own type (`minecraft:wither_skeleton`).
- A pack or mod adds a mob by adding to one tag. We add none: no cat, husk, stray, drowned or squid, villager, golem.
- Exact types only, as the original's exact classes: the `spawned_*` types are not in the tags.
- Thaumcraft's `entBrainyZombie` (elsewhere) and `entFirebat` (Nether) have no type to name today: left out.

### Soul collection in detail
`#processShard`. Additions to 2.1:
- A mob killed by an explosion gives no soul, whoever lit it: in 1.4.7 an explosion's damage names nobody. Horizon names the player for player-lit TNT (`minecraft:player_explosion`), so that type is left out.
- The killer is the damage's causing entity, so arrows count; it must be a player. Creative players collect too.
- Souls of the kill: 1 + the Soul Stealer level of the item in the main hand at that moment, whatever made the kill.
- Slots 0 to 9 in order; the first that is a blank shard **or** a fitting soul shard wins. A blank stack in slot 0 is thus used before a half full shard in slot 1.
- Blank: one less in the stack; a new soul shard, typed, with exactly the kill's souls, appears as a dropped item at the player's feet without a pickup delay.
- A fitting shard that is full takes the kill and gains nothing; the search stops there.
- Untyped: takes the mob's type and gains the souls.
- Damage never goes below 0.

### Shard on a spawner
`(ur, qx, yc...)`, second branch. Additions to 2.4, server only:
- Needs a type; tier, home and special flag do not matter. The spawner's mob must equal `mobtype`: a wither skeleton shard absorbs a plain skeleton spawner, a zombie villager shard a zombie spawner. Port: a spawner of the special form's own type also matches a shard with the flag.
- Gains `between_Tiers` (200) souls, up to 1024. A full shard destroys the spawner all the same.
- The spawner is gone without drops or experience, with its break sound and particles (level event 2001).
- The click counts as not handled (no swing); any other mob's spawner: nothing.
- In creative the original's stack is put back after the click: the spawner goes, the shard gains nothing.
- Port: `block_entity_data` of the spawner, `SpawnData.entity.id`; `level_destroy_block` without drops.

### Shard on a cage
The same method, first branch. Additions to 2.5, server only:
- Refused without a word, shard kept: untyped; tier 0 (under 64 souls); tier 1 to 3 away from home.
- Accepted: the cage takes the type, flag and tier, reads its redstone signal there and then, and spawns at the next tick. The shard is used up. In creative it is kept (vanilla's own rule of that time).
- A filled cage takes the new shard; the first is destroyed (decided, as in the original).
- Tier 4 and 5 are accepted in any dimension, also for a type that is in no tag.
- Port: `use_on` calls `cage::fill(host, pos, mob, special, tier)` of `hooks/src/cage.rs`. The client answers `Consume` when the same test passes there, otherwise `Pass`.

### Shard functions
`mods/oxidized_shards/src/shard.rs`, no engine:
- `Soul { mob, special }`; `Soul::of_kill(kind)` (wither skeleton and zombie villager to their base and the flag) and `Soul::kind` (back again).
- `souls(damage)`, `damage(souls)`, `tier(souls)`, `add(damage, souls) -> damage`.
- `Home { Nether, End, Elsewhere, None }`, `may_fill(tier, home, dimension) -> bool`.
- `pick(slots, soul) -> Option<(slot, Pick)>`: the search of slots 0 to 9; `Pick` is blank, untyped or same.
- `absorbs(soul, spawner_kind) -> bool`; `tooltip(soul, souls)` as lines.

`mods/oxidized_shards/hooks/src/shard.rs`: `read(stack) -> Option<Soul>`, `stack_of(soul, souls) -> ItemStack` (the cage's drop uses it too), `home(host, soul)` and the item part.

### Vile sword
made with `uq.c`, the iron tool material: 250 uses, 6 attack damage, enchantability 14. Sprite 50, stack 1, Combat tab, no tooltip. Wears 1 a hit and 2 a block, breaks cobweb fast, as every sword.
- **Repair** (`#a(ur, ur)`): with corrupted ingots, not iron; two vile swords combine as usual.
- Those are today's iron sword's numbers. Port: template `minecraft:iron_sword`, `minecraft:repairable{items: "oxidized_shards:corrupted_ingot"}`, in the item tag `minecraft:swords` (the enchantable tags follow from it).
- Soul Stealer: 2.7.

### Creative tab
Vanilla has no Miscellaneous or Materials tab any more: the port has one tab, `oxidized_shards:soul_shards` (a tab named like its mod keeps the original's name), title "Oxidized Shards", icon the soul shard. In this order: soul cage, soul forge, soul crystal; the six soul shards of 2.3, untyped (damage 0, 960, 896, 768, 512, 0: the full one is there twice, as in the original); blank soul shard, vile dust, corrupted essence, corrupted fragment, corrupted ingot, vile sword. Vile dust is added: the harness wants every item in a tab. The tab file takes stacks with components, so `build_creative_mode_tab_contents` (section 9) is not needed.
