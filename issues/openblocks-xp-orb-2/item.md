---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks xp_orb_no_fly contract: four scenarios need other steps

/summon of a declared entity needs a UUID, its state goes under horizon:attachments, and in lava the original's orb is dead on its second tick (health 5, 4 damage a tick: EntityXPOrbNoFly#func_70071_h_ on Entity's lava rule), so the rise is measured over one frozen tick. ONE EXPECTATION IS CHANGED: the last scenario asks for $pt >= 9 instead of == 10. The original too gives all 50 points at once (player.func_71023_q); the bar is then 0.66666663 of 15 as a float and the game's query command rounds 9.9999990 down to 9. Paste: [{"name":"an orb summoned 3 blocks up falls to the floor and stays there","level":3,"area":[30,6],"covers":["falls, bounces on the ground (vy x -0.9), drags 0.98 in air"],"steps":[{"state":"position.1","save":"sy"},{"tp":[5,0,-2]},{"summon":"openblocks:xp_orb_no_fly","at":[5,3,0],"nbt":"{UUID:[I;77,1,2,4101]}"},{"tp":[5,0,-2]},{"wait":60},{"command":"data get entity @e[type=openblocks:xp_orb_no_fly,distance=..3,limit=1] Pos[1]","save":"y"},{"expect_value":"abs(($y - $sy)) < 0.5"}]},{"name":"an orb in lava rises by 0.2 blocks in one tick","level":3,"area":[30,6],"covers":["rises in lava at vy 0.2 with a fizz sound"],"steps":[{"setblock":[8,0,0,"minecraft:lava"]},{"tp":[8,0,-2]},{"command":"tick freeze"},{"summon":"openblocks:xp_orb_no_fly","at":[8,0,0],"nbt":"{UUID:[I;77,1,2,4102]}"},{"command":"data get entity @e[type=openblocks:xp_orb_no_fly,distance=..4,limit=1] Pos[1]","save":"y1"},{"command":"tick step 1"},{"command":"data get entity @e[type=openblocks:xp_orb_no_fly,distance=..4,limit=1] Pos[1]","save":"y2"},{"command":"tick unfreeze"},{"expect_value":"abs($y2 - $y1 - 0.2) < 0.05"}]},{"name":"an orb 2 blocks from the player stays where it is for 3 seconds (it does not fly to the player)","level":3,"area":[30,6],"covers":["an experience orb of its value that does not fly to players (no follow target)"],"steps":[{"tp":[25,0,-1]},{"summon":"openblocks:xp_orb_no_fly","at":[25,0,1],"nbt":"{UUID:[I;77,1,2,4103]}"},{"wait":60},{"expect_entity":["openblocks:xp_orb_no_fly",">=1"],"radius":2.5},{"expect_entity":["openblocks:xp_orb_no_fly","==0"],"radius":1.5}]},{"name":"a player standing on an orb of value 50 takes it: level 4 and 10 points into it [b]","level":4,"area":[30,6],"covers":["a player touching it takes its value after the pickup delay (vanilla pickup)"],"steps":[{"command":"experience set @s 0 levels"},{"command":"experience set @s 0 points"},{"tp":[3,0,-1]},{"summon":"openblocks:xp_orb_no_fly","at":[3,0,-1],"nbt":"{UUID:[I;77,1,2,4104],\"horizon:attachments\":{openblocks:{xp_orb:{value:{Value:50s}}}}}"},{"wait":20},{"expect_entity":["openblocks:xp_orb_no_fly","==0"],"radius":2},{"command":"experience query @s levels","save":{"name":"lv","regex":"has (\\d+)"}},{"command":"experience query @s points","save":{"name":"pt","regex":"has (\\d+)"}},{"expect_value":"$lv == 4"},{"expect_value":"$pt >= 9"}]}]

## Resolution

### 2026-12-30T06:17:25Z · @conductor

The four scenarios take the corrected steps and pass in the game (run xo). The points check allows 9 because the game's query rounds 9.9999990 down; the orb gives all 50 points at once, as the original.
