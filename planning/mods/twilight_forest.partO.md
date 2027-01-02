# Twilight Forust part O (Completes part N)

Slice tf-stats. Source: the TF 1.4.7 entity, feature and biome classes, the plant block class and en_US.xml, read in this slice. Obfuscated class names are not transcribed; where a spawn entry uses one, it is marked "vanilla class, identity unverified". "inherited" means the vanilla 1.4.7 value of the parent class (monster experience 5, animal experience 1 to 3, spider attack 2, zombie attack 4, wild wolf attack as 1.4.7 has it). "unverified" means not read. Values taken from part C, C2 or D (not re-read here) are marked "(part X)".

## JOB 1: creature rows

Columns: creature | attack | armour | experience | speed | width x height | drops (item, count, chance) | fire immune | special attack.

Armour: no armour value is read in any of these classes; every row is "unverified" unless marked otherwise. Fire immunity: no fire-immunity check is present in the entity classes read; "no" means no check found, not a confirmed value.

| creature | attack | armour | experience | speed | w x h | drops | fire immune | special attack |
|---|---|---|---|---|---|---|---|---|
| bighorn | none (passive) | unverified | inherited (1 to 3) | unverified | 0.9 x 1.3 | base sheep-type drops, unverified | no | none; spawns babies |
| boar | none (passive) | unverified | inherited (1 to 3) | unverified | 0.9 x 0.9 | base drops, unverified | no | none |
| deer | none (passive) | unverified | inherited (1 to 3) | unverified | 0.7 x 2.3 | leather (up.aF) nextInt(3)+nextInt(1+L), count 1 each; raw venison or cooked venison (cooked when burning) nextInt(3)+1+nextInt(1+L), count 1 each | no | none; refuses right-click while holding a bucket-type item |
| bunny | none (passive) | unverified | inherited (1 to 3) | unverified (wander 0.38) | 0.3 x 0.7 | none recorded in class (base drops, unverified) | no | none; 4 colour types (0 to 3) |
| squirrel | none (passive) | unverified | inherited (1 to 3) | unverified (wander 0.38) | 0.3 x 0.7 | base drops, unverified | no | none; no fall damage |
| tiny bird | none (passive) | unverified | inherited (1 to 3) | unverified | 0.3 x 0.7 | base bird drop: one feather (part C) | no | none; 4 colours (brown, blue, red, gold) |
| raven | none (passive) | unverified | inherited (1 to 3) | unverified (0.25) | 0.3 x 0.7 | feather (TFItems.feather), base rate | no | none; look helper (ravens look at their target) |
| penguin | none (passive) | unverified | inherited (1 to 3) | unverified | unverified | base drops, unverified | no | none; wander with 0.02 range check |
| redcap | 5 (part C) | unverified | 20 (part C) | 0.28 | 0.9 x 1.4 | coal (up.m), normal rate, unverified item | no | melee at 0.2 reach; light TNT and plant TNT via AI |
| redcap sapper | unverified | unverified | unverified | unverified | unverified | unverified | no | light and plant TNT (AI, part C) |
| swarm spider | 2 base, plus a 1-in-4 extra 1 when off the ground (unverified meaning) | unverified | inherited (5) | inherited | 0.8 x 0.4 | unverified | no | on death spawns 1 to 2 more (trigger unverified) |
| hedge spider | 2 inherited | unverified | inherited (5) | inherited | inherited (spider) | inherited spider drops | no | none |
| king spider | 6 | unverified | inherited (5) | 0.35 | 1.6 x 1.6 | unverified | no | on death spawns a skeleton druid that rides it (part C2); never despawns |
| hostile wolf | unverified (wolf base) | unverified | inherited | inherited | inherited | inherited | no | none |
| mist wolf | 6 | unverified | inherited (5) | inherited | 1.4 x 1.9 | unverified | no | bonus damage under a brightness test (unverified value) |
| kobold | 3 | unverified | inherited (5) | unverified | 0.8 x 1.1 | gold nugget (up.bq) 1 + looting, 1 in 2 | no | none |
| skeleton druid | unverified | unverified | inherited (5) | unverified | unverified | torchberries (TFItems.torchberries) nextInt(3+L), count 1 each; bone (up.aX) nextInt(3+L), count 1 each | no | fires a fireball-sound attack (damage unverified) |
| wraith | unverified | unverified | inherited (5) | unverified | unverified | unverified | no | flies; daylight burn check unverified |
| minotaur | 7 | unverified | inherited (5) | 0.25 | unverified | raw meef (TFItems.meefRaw) nextInt(2)+nextInt(1+L), count 1 each (cooked steak when burning); maze map focus (TFItems.mazeMapFocus) 1 | no | charge (part C) |
| minoshroom | unverified | unverified | inherited (5) | unverified | 1.49 x 2.9 | meef stroganoff (TFItems.meefStroganoff) nextInt(4)+2+nextInt(1+L), count 1 each | no | spawns holding a minotaur axe |
| maze slime | 2 contact (unverified) | unverified | inherited (5) | 0.1 per size | size based | charm of keeping 1 (TFItems.charmOfKeeping1) count 1 | no | splits; health 2 x size x size, size 2 or 4 |
| fire beetle | 4 | unverified | inherited (5) | 0.25 | 1.1 x 0.75 | unverified | fire breath sets fire (no fire immunity check) | fire breath (range 5, cooldown 30, 0.1 spread) |
| slime beetle | 4 | unverified | inherited (5) | 0.25 | 0.9 x 1.75 | unverified | no | slime projectile (magic attack, cooldown 30, part C) |
| pinch beetle | 8 | unverified | inherited (5) | 0.25 | 1.2 x 1.1 (1.9 x 2.0 carrying) | unverified | no | carries a rider; charges |
| tower golem | 9 | unverified | 40 (part C) | 0.25 | 1.6 x 2.8 | iron ingot (up.o) nextInt(3) and 3+nextInt(3) rolls, count 1 each | no | pushes target up 0.4 on hit (part C) |
| tower broodling | 4 (1 in 2) else 2 | unverified | inherited (5) | inherited (swarm spider) | inherited (0.8 x 0.4) | unverified | no | extra damage when airborne (part C) |
| tower termite | 5 | unverified | inherited (5) | 0.27 | 0.3 x 0.7 | unverified | no | none |
| mini ghast | fireball (damage unverified) | unverified | 160 (part C2, tower ghast class) | flight (unverified) | 1.1 x 1.5 | unverified | unverified (ghast family) | large fireball toward target |
| tower ghast | fireball (damage unverified) | unverified | 160 (part C2) | flight (unverified) | 4.0 x 6.0 | unverified | unverified (ghast family) | large fireball within 10 blocks after aggro build-up (20 ticks) |
| tower boss | unverified | unverified | unverified | flight (unverified) | 16 x 24 | unverified | unverified | unverified (no max health method found in the class) |
| loyal zombie | 7 (part C2) | unverified | inherited (5) | 0.3 | inherited (zombie) | base zombie drops, unverified | no | attacks hostile mobs (part C2) |
| lich | 6 | unverified | unverified | unverified | 1.1 x 2.5 | ender pearl (up.bn) nextInt(4+L)+1, count 1 each; bone (up.aX) nextInt(5+L)+5, count 1 each; gold things 2+nextInt(2+L) (five types, part D) | no | bolt (6 damage) or bomb; 5-point shield; teleports after hits |
| lich minion | zombie base, unverified | unverified | inherited (5) | zombie base | zombie base | base equipment drops, unverified | no | zombie-type melee |
| naga | 6 | unverified | unverified | 0.6 at start | 1.75 x 3.0 | unverified (base) | no | 6 melee with a 20-tick cooldown inside 4 blocks (part D); health 120 / 200 / 250 by difficulty 1 / 2 / 3 |
| naga segment | 2 contact on non-naga, unverified | unverified | unverified | unverified | 1.75 x 1.95 | unverified | no | segment touch (part D) |
| hydra | heads: bite does 48 to every mob in the 1-block box above the head; flame 19 over 3 s; mortar direct 18 plus 5 fire | unverified | 500 (value returned by the experience-like method, unverified which) | unverified | 16 x 12 | hydra chop (TFItems.hydraChop) nextInt(3+L)+5 stacks of 5; fiery blood (TFItems.fieryBlood) nextInt(4+L)+7, count 1 each; trophy (TFItems.trophy) 1 | no | three front heads plus secondary attacks (part D) |
| quest ram | unverified | unverified | unverified | unverified | 1.25 x 2.9 | unverified | no | colour changing (sheep-type AI) |
| death tome | 4 | unverified | unverified | unverified | unverified | paper (up.aK) nextInt(3+L), count 1 each; book and quill (up.bF) or book (up.aL) at a 1 in 5 roll; magic map focus 1 | no | magic attack (TOME id 2, cooldown 60, part C) |
| mosquito swarm | 3 | unverified | unverified | 0.23 | 0.7 x 1.9 | unverified | no | applies a potion on hit (part C; potion unverified) |
| boggard | unverified | unverified | unverified | 0.28 | 0.8 x 1.1 | maze map focus 1+i at 1 in 5; iron boots (up.ag) 1+i at 1 in 6; iron pickaxe (up.g) 1+i at 1 in 9 (names table; implausible for a boggard, verify) | no | shy when not hurt recently (part C2) |

Notes on rows: the hydra experience value 500 comes from a method returning 500 that may not be experience; the hydra health 360 is from part D, not re-read here. Mini and tower ghast experience 160 is from part C2.

## JOB 2: structures and spawn lists

Feature list (TFFeature): each feature has an id and a size argument 0 to 3 (1 small, 2 medium, 3 large in the hill case; the other features use it as a size class). Monster lists are (class, weight, min group, max group).

- Small hollow hill (id 1, size 1): redcap 10 (4-4), swarm spider 10 (4-4), kobold 10 (4-8), vanilla class qp 10 (4-4), vanilla class qr 10 (4-4).
- Medium hollow hill (id 2, size 2): redcap 10 (4-4), kobold 10 (4-8), swarm spider 10 (4-4), qn 10 (4-4), qp 10 (4-4), qc 10 (4-4), fire beetle 5 (4-4).
- Large hollow hill (id 3, size 3): redcap sapper 1 (1-4) and 2 (1-4), slime beetle 5 (4-4) and 10 (4-4), redcap 10 (4-4), qn 10 (4-4), qb 10 (4-4), qc 10 (4-4), qd 1 (1-4), wraith 2 (1-4), fire beetle 10 (4-4), pinch beetle 10 (2-4).
- Labyrinth (underground maze, id 13, size 3): minotaur 20 (2-4), qb 10 (4-4), qc 10 (4-4), maze slime 10 (4-4), qd 1 (1-4), fire beetle 10 (4-4), slime beetle 10 (4-4), pinch beetle 10 (2-4).
- Underground (id 255): qp 10 (4-4), qr 10 (4-4), qn 10 (4-4), qc 1 (4-4), qo 10 (4-4), qd 1 (1-4), kobold 10 (4-8).
- Dark tower (id 14, size 1): tower golem 10 (4-4), qn 10 (4-4), qc 10 (4-4), qd 2 (1-4), mini ghast 10 (1-4), tower broodling 10 (8-8), pinch beetle 10 (2-4); second list: tower ghast 10 (1-4). Water list: ph 10 (4-4).
- Lich tower (the Wizard Tower, id 6, size 1): qr 10 (4-4), qn 10 (4-4), qc 1 (4-4), qd 1 (1-4), death tome 10 (4-4).
- Hedge maze (id 4), naga courtyard (id 5), hydra lair (id 12), quest grove (id 9), floating ruins (id 11), glacier maze (id 7), knight stronghold (id 15): no monster registration in TFFeature. Their creatures come from biome lists or are placed by the structure; unverified.

Biome lists (checked against the biome constructors, as part N asked): base list (K) has bighorn 12 (4-4), boar 10 (4-4), unnamed class oy 10 (4-4), deer 15 (4-5), unnamed class pk 5 (4-4), tiny bird 15 (4-8), squirrel 10 (2-4), bunny 10 (4-5), raven 10 (1-2). Ambient list (M): mobile firefly 10 (8-8). Dark forest (J): qd 1 (1-4), qr 5 (1-4), qn 5 (1-4), mist wolf 10 (1-4), skeleton druid 10 (1-4), king spider 10 (1-4), kobold 10 (4-8). Swamp (J): mosquito swarm 10 (1-1), qc 10 (4-4), qr 10 (4-4). Glacier (K): penguin 10 (4-4). Twilight lake (L): ph 10 (4-4).
Part N matched on every count and group, except the base list animal entries, which resolve to unnamed classes oy (10) and pk (5). Their identities stay unverified.

## JOB 3: plant metadata (block plant, metas 0 to 15)

Names from en_US.xml: meta 8 Fiddlehead, meta 9 Mushgloom, meta 13 Torchberry Plant, meta 14 Root Strands. Metas 0 to 7, 10 to 12 and 15 have no name entry; their names are unverified.

Constants in BlockTFPlant: TORCHBERRY_META = 13, ROOT_STRAND_META = 14. Light table by meta (0 to 15): 0,0,0,0,0,0,0,0,0,3,8,5,0,8,0,0. Grass tint: metas 8 and 11 (per part N's tint read).

## Oddities

- Boggard drop ids (iron boots, iron pickaxe) come from the names table and look wrong for the creature. Recommend the port uses the item the boggard should drop once the item table is confirmed.
- Death tome paper vs enchanted book: part C called the first drop an enchanted book; the names table maps the same id to paper. Unverified which is right.
- Hydra max health: part D gives 360 fixed; the 500 method here is not confirmed as health.
- Mosquito, king spider, mist wolf, lich and tower-golem numbers are the attack values returned by the attack methods, read from source.
- Unverified: all armour values, most experience values, the swarm spider extra-damage trigger, tower boss stats, lich minion stats, wraith and penguin drops, the identity of the obfuscated vanilla spawn classes (qb, qc, qd, qn, qo, qp, qr, oy, pk, ph), the feature size argument meaning, and the names of plant metas 0 to 7, 10 to 12 and 15.
