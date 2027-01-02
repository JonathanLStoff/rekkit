# Twilight Forust outline part K1: creature models (clean room)

Units: model units (1/16 block). Y points down, as in the source model space. Pivot = where the part hinges. Box = origin (x,y,z) relative to the pivot, size (w,h,d), inflation. Angles are radians unless marked deg. Texture size = texW x texH (default 64x32 when not set). "uv" = texture offset. "mirror" = mirrored box. "amp" = limb swing amplitude, "t" = age in ticks, "s" = limb swing phase.

Texture and renderer fields are at the bottom of each section once the render classes are read.

## Bighorn (ModelTFBighorn, base: biped-free ModelBase, texture 64x32 default)
- head: pivot (0,6,-8). box (-3,-4,-6) 6x6x7 uv(0,0). mirror no, infl 0.
- head horns/ears (all on head, pivot inherits head): uv(28,16) (-5,-4,-4) 2x2x2; uv(16,13) (-6,-5,-3) 2x2x4; uv(16,19) (-7,-4,0) 2x5x2; uv(18,27) (-8,0,-2) 2x2x3; uv(28,27) (-9,-1,-3) 2x2x1. Mirror set on x: uv(28,16) (3,-4,-4) 2x2x2; uv(16,13) (4,-5,-3) 2x2x4; uv(16,19) (5,-4,0) 2x5x2; uv(18,27) (6,0,-2) 2x2x3; uv(28,27) (7,-1,-3) 2x2x1. All infl 0.
- body: pivot (0,5,2). box (-4,-9,-7) 8x15x6 uv(36,10), infl 0. No start rotation (0,0,0).
- legs (four, same box): box (-2,0,-2) 4x12x4 uv(0,16), infl 0. Pivots: front-right (-3,12,7)... named c; d (3,12,7); e (-3,12,-5); f (3,12,-5).
- Animation: none in the constructor. Head pitch and yaw come from the look angles (base class, not read: unverified). Legs use the base quadruped swing.

## BighornFur (ModelTFBighornFur, base axg)
- head: pivot (0,6,-8). box (-3,-4,-4) 6x6x6 uv(0,0), infl 0.6.
- body: pivot (0,5,2). box (-4,-9,-7) 8x15x6 uv(28,8), infl 0.5. No start rotation.
- legs: box (-2,0,-2) 4x6x4 uv(0,16), infl 0.4. Pivots as Bighorn: (-3,12,7), (3,12,7), (-3,12,-5), (3,12,-5).
- The fur is only a larger shell over the Bighorn shape, the shell is 0.4 to 0.6 bigger; the legs are shorter (6 instead of 12).

## Boar (ModelTFBoar, base axe = quadruped, head offset 6, scale 0)
- The base sets an extra field to 4.0 (unverified meaning).
- head: pivot (0,12,-6). box (-4,-2,-6) 8x7x6 uv(0,0). snout child of head: uv(28,0) (-3,1,-9) 6x4x3. tusks child of head: uv(17,17) (3,2,-9) 1x2x1 and uv(17,17) (-4,2,-9) 1x2x1.
- body: pivot (0,11,2). box (-5,-8,-7) 10x14x8 uv(28,10). start rotation x = 1.570796 (90 deg), y 0, z 0.
- legs: box (-2,0,-2) 4x6x4 uv(0,16). Pivots: c (-3,18,7), d (3,18,7), e (-3,18,-5), f (3,18,-5).
- Animation: vanilla quadruped rule (base class, not read: unverified): leg swing angle = cos(s*0.6662)*1.4*amp for two diagonal legs and cos(s*0.6662+pi)*1.4*amp for the other pair. Head pitch and yaw follow the look angles.

## Bunny (ModelTFBunny, base axa, texture 32x32)
- head: pivot (0,22,-1). box "head" (-2,-4,-3) 4x4x4 uv(0,0). ear2 box (-2.5,-8,-0.5) 2x4x1 uv(16,0). ear1 box (0.5,-8,-0.5) 2x4x1 uv(16,0). All mirrored.
- body: pivot (0,21,0). box (-2,-1,-2) 4x3x5 uv(0,8). Mirror yes. Start rotation 0.
- tail: pivot (0,20,3). box (-1,-1,0) 2x2x2 uv(0,18). Mirror yes.
- legs: box (0,0,0) 1x1x1 uv(0,16). Pivots: leg1 (-2,23,2), leg2 (1,23,2), leg3 (-2,23,-2), leg4 (1,23,-2). Mirror yes.
- Animation: head.x (pitch) = look pitch in rad, head.y (yaw) = look yaw in rad. leg1.x = cos(s*0.6662)*1.4*amp; leg4.x = same as leg1. leg2.x = cos(s*0.6662+pi)*1.4*amp; leg3.x = same as leg2. Tail and body fixed. No idle motion.

## Deer (ModelTFDeer, base axe = quadruped, head offset 12, scale 0)
- The base sets an extra field to 10.0 (unverified meaning).
- head: pivot (0,4,-7). box (-2,-8,-6) 4x6x6 uv(0,5). muzzle child of head: uv(52,0) (-1.5,-5,-9) 3x3x3.
- antler boxes on head, all uv(20,0), infl 0: (-3,-10,-2) 2x2x2 listed twice (same box, duplicate); (-4,-10,-1) 1x1x3; (-5,-11,1) 1x1x5; (-5,-14,2) 1x4x1; (-6,-17,3) 1x4x1; (-6,-13,0) 1x1x3; (-6,-14,-3) 1x1x4; (-7,-15,-6) 1x1x4; (-6,-16,-9) 1x1x4; (-7,-18,-1) 1x5x1; (-6,-19,-6) 1x5x1. Mirror side: (1,-10,-2) 2x2x2; (3,-10,-1) 1x1x3; (4,-11,1) 1x1x5; (4,-14,2) 1x4x1; (5,-17,3) 1x4x1; (5,-13,0) 1x1x3; (5,-14,-3) 1x1x4; (6,-15,-6) 1x1x4; (5,-16,-9) 1x1x4; (6,-18,-1) 1x5x1; (5,-19,-6) 1x5x1.
- neck: child of body, no pivot call (at body pivot). box (-2.5,-8,-11) 3x9x4 uv(10,19). start rotation x = 4.974188 (285 deg).
- body: pivot (1,5,2). box (-4,-10,-7) 6x18x8 uv(36,6). start rotation x = 1.570796 (90 deg).
- legs: c box (-3,0,-2) 2x12x3 uv(0,17), pivot (0,12,9). d box (-1,0,-2) 2x12x3 uv(0,17), pivot (2,12,9). e box (-3,0,-3) 2x12x3 uv(0,17), pivot (0,12,-5). f box (-1,0,-3) 2x12x3 uv(0,17), pivot (2,12,-5).
- Animation: vanilla quadruped rule (base not read: unverified). Head pitch and yaw follow look angles.

## Squirrel (ModelTFSquirrel, base axa, texture 32x32)
- body: pivot (0,21,0). box (-2,-1,-2) 4x3x5 uv(0,8). mirror yes.
- legs: box (0,0,0) 1x1x1 uv(0,16). Pivots leg1 (-2,23,2), leg2 (1,23,2), leg3 (-2,23,-2), leg4 (1,23,-2). Legs 1 and 4 use one phase; 2 and 3 the other.
- head: pivot (0,22,-2). box (-2,-5,-3) 4x4x4 uv(0,0). ear2 box (-2,-6,-0.5) 1x1x1 uv(16,0). ear1 box (1,-6,-0.5) 1x1x1 uv(16,0).
- tail: pivot (0,21,2). base box (-0.5,-1.5,0.5) 1x1x1 uv(0,18). fluff1 child of tail, no pivot (at tail pivot): box (-1.5,-4,1) 3x3x3 uv(0,20). fluff2 child of fluff1, pivot (-1.5,-4,2.5): box (0,-3,-1.5) 3x3x3 uv(0,20). fluff3 child of fluff2, pivot (-1.5,-3,0): box (1.5,-3,-1.5) 3x3x3 uv(0,26).
- Animation: head pitch = look pitch rad, yaw = look yaw rad. Legs: leg1.x = cos(s*0.6662)*1.4*amp, leg4 same; leg2.x = cos(s*0.6662+pi)*1.4*amp, leg3 same.
  - If amp > 0.2: w = min(amp, 0.6). tail.x = (cos(t*0.6662)*1.0 - pi/3)*w. fluff2.x = cos(t*0.7774)*1.2*w. fluff3.x = cos(t*0.8886 + pi/2)*1.4*w.
  - Else (idle): tail.x = 0.2 + cos(t*0.3335)*0.15. fluff2.x = 0.1 + cos(t*0.4445)*0.2. fluff3.x = 0.1 + cos(t*0.5555)*0.25.

## TinyBird (ModelTFTinyBird, base axa, texture 32x32)
- head: pivot (0,20.5,-0.5). box (-1.5,-1.5,-1.5) 3x3x3 uv(0,0), mirror yes.
- beak: child of head, pivot (0,0.5,-2). box (-0.5,-0.5,-0.5) 1x1x1 uv(12,0).
- body: pivot (0,20,0). box (-1.5,0,-1) 3x3x3 uv(0,6). mirror yes.
- rightarm: pivot (-1.5,20.5,1). box (-1,0,-1.5) 1x2x3 uv(12,2). leftarm: pivot (1.5,20.5,1). box (0,0,-1.5) 1x2x3 uv(12,2), mirror yes.
- rightleg: pivot (-1.5,23,0). box (0,0,0) 1x1x1 uv(0,12). leftleg: pivot (0,23,0). box (0.5,0,0) 1x1x1 uv(0,12).
- tail: pivot (0,22,2). box (-1.5,-0.5,0) 3x1x2 uv(0,14).
- Animation: head pitch and yaw from look angles. rightleg.x = cos(s*0.6662)*1.4*amp; leftleg.x = cos(s*0.6662+pi)*1.4*amp. rightarm.z = t (age in ticks, raw, not wrapped); leftarm.z = -t. This flap is the raw tick count, so it grows without limit; see oddities.
- Baby form (isChild): the head is drawn on its own, moved by (0,5*k,0.75*k), with k the scale. Body, legs and arms are drawn at half size (scale 1/2) and moved by (0,24*k,0). The tail is not drawn.

## Raven (ModelTFRaven, base axa, texture 32x32)
- head: pivot (0,18,0). box (-1.5,-1.5,-3) 3x3x3 uv(0,0). mirror yes.
- beak1: child of head, pivot (0,0,-2.5). box (-0.5,-1,-2) 1x1x2 uv(12,0). start rotation x = pi/12 (15 deg).
- beak2: child of head, pivot (0,0,-2.5). box (-0.5,0,-2) 1x1x2 uv(12,0). start rotation x = -pi/12 (-15 deg).
- body: pivot (0,17,1). box (-1.5,0,-1) 3x4x6 uv(0,6). start rotation x = -pi/6 (-30 deg). mirror yes.
- rightarm: pivot (-1.5,18,1). box (-1,0,-1.5) 1x3x6 uv(0,16). leftarm: pivot (1.5,18,1). box (0,0,-1.5) 1x3x6 uv(0,16). mirror yes.
- rightleg: pivot (-1.5,21,1). box (0,0,0) 1x2x1 uv(14,16). rightfoot child of rightleg, pivot (0,2,1). box (0,-1,-2) 1x1x2 uv(14,20). start rotation x = pi/6 (30 deg).
- leftleg: pivot (0.5,21,1). box (0,0,0) 1x2x1 uv(14,16). leftfoot child, pivot (0,2,1), box (0,-1,-2) 1x1x2 uv(14,20), start x = pi/6.
- tail: pivot (0,21,4). box (-1.5,-0.5,0) 3x1x3 uv(0,25). start rotation x = -pi/6 (-30 deg).
- Animation: head pitch = look pitch rad; head yaw = look yaw rad; head roll z = -pi/12 when the yaw argument is above 5.0, else 0. rightleg.x = cos(s*0.6662)*1.4*amp; leftleg.x = cos(s*0.6662+pi)*1.4*amp. rightarm.z = t (raw ticks), leftarm.z = -t (raw ticks). Same flap issue as TinyBird.

## Penguin (ModelTFPenguin, base axa, texture 64x32)
- body: pivot (0,14,0). box (-4,0,-4) 8x9x8 uv(32,0).
- rightarm: pivot (-4,15,0). box (-1,-1,-2) 1x8x4 uv(34,18). leftarm: pivot (4,15,0). box (0,-1,-2) 1x8x4 uv(24,18). leftarm mirror yes.
- rightleg: pivot (-2,23,0). box (-2,0,-5) 4x1x8 uv(0,16). leftleg: pivot (2,23,0). box (-2,0,-5) 4x1x8 uv(0,16).
- head: pivot (0,13,0). box (-3.5,-4,-3.5) 7x5x7 uv(0,0). beak child of head, pivot (0,-1,-4): box (-1,0,-1) 2x1x2 uv(0,13).
- Animation: head pitch/yaw from look angles. rightleg.x = cos(s)*0.7*amp; leftleg.x = cos(s+pi)*0.7*amp (no 0.6662 factor, unlike the others). rightarm.z = t (raw ticks), leftarm.z = -t.
- Baby form: same as TinyBird (head offset (0,5k,0.75k), rest at 1/2 scale, offset (0,24k,0), no separate tail here).

## Kobold (ModelTFKobold, base aww = biped, texture 64x32)
- head: pivot (0,13,0). box (-3.5,-7,-3) 7x6x6 uv(0,0).
- body: pivot (-3.5,12,-2). box (0,0,0) 7x7x4 uv(12,19).
- arm A: pivot (-3.5,12,0). box (-3,-1,-1.5) 3x7x3 uv(36,17). Mirror yes (later set to no for the other arm, see below).
- arm B: pivot (3.5,12,0). box (0,-1,-1.5) 3x7x3 uv(36,17). mirror no.
- legs: h pivot (-2,19,0), box (-1.5,0,-1.5) 3x5x3 uv(0,20). i pivot (2,19,0), same box uv(0,20).
- ears on the head: rightear pivot (3.5,-3,-1), box (0,-4,0) 4x4x1 uv(48,20), start x = pi/12 (15 deg), z = -0.3490659 (-20 deg). leftear pivot (-3.5,-3,-1), box (-4,-4,0) 4x4x1 uv(48,25), start x = -pi/12, z = +0.3490659 (20 deg).
- snout: child of head, pivot (0,-2,-3), box (-1.5,-2,-2) 3x2x3 uv(28,0).
- jaw: child of head, pivot (0,-2,-3), box (-1.5,0,-2) 3x1x3 uv(28,5), start x = 0.20944 (12 deg).
- Animation: head yaw = look yaw rad, pitch = look pitch rad. legs: h.x = cos(s*0.6662)*1.4*amp; i.x = cos(s*0.6662+pi)*1.4*amp. Arms: both get a base x of -0.47123894 (-27 deg), then arm A x += sin(t*0.267)*0.25 and arm B x -= sin(t*0.267)*0.25 (flutter). Arm z: A z = cos(t*0.19)*0.15 + 0.05; B z = -(same). The arm swing from s is computed and then overwritten (dead code: unverified intent).
- Jaw: x = 1.44 (82.5 deg) while the entity is in a jump state, else 0.20944. The jump state is a flag set from an entity field (meaning unverified).

## Renderers, textures, scale, shadow, extra passes
- Pending for these 10 models: texture file and size, render scale, shadow size. Filled in the next section.

## Minotaur (ModelTFMinotaur, base aww biped, texture 64x32 default)
- horn1a: uv(24,0) pivot (4,-6,0) box (0,-1,-1) 3x2x2, child of head; rot y = pi/12 (15 deg).
- horn1b: child of horn1a, uv(24,2) pivot (2.75,0,0) box (-1,-4,-1) 2x4x2, rot x = pi/6 (30 deg), rot y = -pi/6 (-30 deg).
- horn2a: uv(24,0) pivot (-4,-6,0) box (-3,-1,-1) 3x2x2, child of head; rot y = -pi/12.
- horn2b: child of horn2a, uv(24,2) pivot (-2.75,0,0) box (-1,-4,-1) 2x4x2, rot x = pi/6, rot y = pi/6.
- snout: child of head, uv(9,12) pivot (0,-2,-4) box (-2,-1,-1) 4x3x1.
- Animation: biped base (not read: unverified).

## SkeletonDruid (ModelTFSkeletonDruid, base aww biped, texture 64x32 default)
- body e: uv(8,16) pivot (0,0,0) box (-4,0,-2) 8x12x4.
- right arm f: uv(0,16) pivot (-5,2,0) box (-1,-2,-1) 2x12x2. left arm g: uv(0,16) pivot (5,2,0) box (-1,-2,-1) 2x12x2, mirror yes.
- right leg h: uv(0,16) pivot (-2,12,0) box (-1,0,-1) 2x12x2. left leg i: same, pivot (2,12,0), mirror yes.
- dress (outer layer, drawn after the base): uv(32,16) pivot (0,0,0) box (-4,12,-2) 8x12x4.
- Animation: biped base (unverified).

## Ghast (ModelTFGhast, base axa, tower ghast)
- body: uv(0,0) pivot (0,8,0) box (-8,-8,-8) 16x16x16. Body rotation: x = look pitch rad, y = look yaw rad.
- 9 tentacles, each a child of body, uv(0,0), box (-1,0,-1) 2 wide x L x 2 deep. L = 8 to 14, chosen by a fixed seed (1660) in index order (exact lengths not listed: unverified, port must fix them once).
- Tentacle pivots (x, 7, z) for index 0 to 8: (-3.75,7,-5), (1.25,7,-5), (6.25,7,-5), (-6.25,7,0), (-1.25,7,0), (3.75,7,0), (-3.75,7,5), (1.25,7,5), (6.25,7,5).
- Animation: tentacle i rotation x = 0.2*sin(t*0.3 + i) + 0.4 (t = age in ticks). Body fixed otherwise.

## Wraith (ModelTFWraith, base aww biped)
- dress: uv(40,16) pivot (0,0,0) box (-4,12,-2) 8x12x4, outer layer.
- Animation (p = biped attack progress 0 to 1, t = age): a = sin(p*pi), b = sin((1-(1-p)^2)*pi). Both arms: x base -pi/2; y: right = -(0.1 - a*0.6), left = 0.1 - a*0.6; x -= a*1.2 - b*0.4 on both. Sway: right z += cos(t*0.09)*0.05 + 0.05, left z -= same; right x += sin(t*0.067)*0.05, left x -= same.

## SwarmSpider (ModelTFSwarmSpider, base axo spider)
- Same geometry as the spider. Only change: inflation passed to the base is halved (f5 * 0.5).

## LoyalZombie (ModelTFLoyalZombie, base axx zombie)
- Same geometry as the zombie. Before drawing, colour is multiplied by (0.25, 2.0, 0.25) (green tint).

## MosquitoSwarm (ModelTFMosquitoSwarm, base axa, default 64x32)
- core: pivot (0,-4,0) box (-4,0,-2) 1x1x1, texture offset random (0..27, 0..27) per part.
- Nodes (children of core), random uv each: node1 pivot (2,-1,-6) box (-5.5,-5,-13); node2 pivot (0,-7,-1) box (-5.5,-13,-5); node3 pivot (5,-2,-1) box (-13,-5,-5); node4 = node1 shape; node5 = node2 shape; node6 = node3 shape. All boxes 1x1x1.
- Each node carries 16 bug boxes, 1x1x1, at random offsets (each axis (rand - rand) * 4), pivot on a circle of radius 11 at angle i * 22.5 deg, rotation y = that angle. (Random values not fixed: port must fix them.)
- Render: core inflation = passed scale / 2.
- Animation, T = age + partial tick:
  - core: y = T/5, x = sin(T/5)/4, z = cos(T/5)/4.
  - node1: y = T/2, x = sin(T/6)/2, z = cos(T/5)/4.
  - node2: y = sin(T/2)/3, x = T/5, z = cos(T/5)/4.
  - node3: y = sin(T/7)/3, x = cos(T/4)/2, z = T/5.
  - node4: x = T/2, z = sin(T/6)/2, y = sin(T/5)/4.
  - node5: z = sin(T/2)/3, y = cos(T/5)/4, x = cos(T/5)/4.
  - node6: z = cos(T/7)/3, x = cos(T/4)/2, y = T/5.

## Moonworm (ModelTFMoonworm, base axa, texture 32x32)
- Shape1: uv(0,4) pivot (-1,7,3) box (-1,-1,-1) 4x2x2. Shape2: uv(0,8) pivot (3,7,0) box (-1,-1,-1) 2x2x4. Shape3: uv(0,14) pivot (2,7,-2) box (-1,-1,-1) 2x2x2. head: uv(0,0) pivot (-3,7,2) box (-1,-1,-1) 2x2x2.
- Pivot y is 7 for all four segments. Only when yaw delay is 0: time = desired yaw - current yaw - partial tick. Each segment's pivot y += min(0, sin(time/2 + k)), k = 0 head, 1 Shape1, 2 Shape2, 3 Shape3. The segments dip only while turning.

## DeathTome (ModelTFDeathTome, base awp = book base; book shell parts come from the base: unverified)
- Loose pages (uv(24,10), box (0,-4,z) 5x8x0, a flat sheet): page1 z = -8; page2 z = 9; page3 z = 11; page4 z = 7.
- Book pivot: (0,4 + sin(B*0.3)*2, 0), B = age + partial tick. Open angle = (sin(B*0.4)*0.3 + 1.25)*0.9.
- Cover parts y: a = pi + open; b = -open; c = open; d = -open; e = open - open*2*0.4; f = open - open*2*0.6. c, d, e, f also get a shift of sin(open).
- Book z-tilt h = -0.8727 (-50 deg). Whole model yaw y = rotate (rad) + pi/2.
- Pages: page1 y = B/4, x = sin(B/5)/3, z = cos(B/5)/5. page2 y = B/3, x = sin(B/5)/3, z = cos(B/5)/4 + 2. page3 y = B/4, x = -sin(B/5)/3, z = cos(B/5)/5 - 1. page4 y = B/4, x = -sin(B/2)/4, z = cos(B/7)/5.
- Culling is off while drawing.

## Firefly (ModelTFFirefly, base axa, texture 64x32 default)
- legs: uv(0,21) box (-4,7.9,-5) 8x1x10. fatbody: uv(0,11) box (-2,6,-4) 4x2x6. skinnybody: uv(0,0) box (-1,7,-5) 2x1x8.
- glow: uv(20,0) box (-5,5.9,-9) 10x0x10, a flat plane. It is not drawn in the render pass (only legs, fatbody, skinnybody are).
- No animation.

## TinyFirefly (ModelTFTinyFirefly, base axa)
- glow1: uv(20,0) box (-5,-5,0) 10x10x0, a flat quad. Drawn alone, scale = firefly glow size * 0.0625. Texture file: /twilightforest/firefly-tiny.png (from the renderer).

## Cicada (ModelTFCicada, base axa, texture 64x32 default)
- legs: uv(0,21) box (-4,7.9,-5) 8x1x9. fatbody: uv(0,11) box (-2,6,-4) 4x2x6. skinnybody: uv(0,0) box (-1,7,-5) 2x1x8.
- eye1: uv(20,15) box (1,5,2) 2x2x2. eye2: uv(20,15) box (-3,5,2) 2x2x2.
- wings: uv(20,0) box (-4,5,-7) 8x1x8. Drawn with the rest.
- No animation (wing flap not in this model: unverified where it is driven).

## TowerGolem (ModelTFTowerGolem, base axr = iron golem)
- Same geometry as the iron golem. Arms c (right) and d (left).
- Attack timer > 0: c.x = d.x = -2 + 1.5*tri(attackTimer - partial, 10).
- Else: c.x = (-0.2 + 1.5*tri(age, 13))*swing; d.x = (-0.2 - 1.5*tri(age, 13))*swing.
- tri(x, p) = (abs(x mod p - p/2) - p/4)/(p/4): triangle wave from -1 to 1 with period p.

## FireBeetle (ModelTFFireBeetle, base axa, texture 64x32)
- thorax: uv(0,22) pivot (0,18,-4.5) box (-4.5,-4,0) 9x8x2.
- connector1: uv(0,12) pivot (0,18,-3) box (-3,-3,0) 6x6x1. connector2: uv(0,12) pivot (0,18,-4) box (-3,-3,-1) 6x6x1.
- RearEnd: uv(22,9) pivot (0,18,7) box (-6,-9,-4) 12x14x9, start x = pi/2.
- head: uv(0,0) pivot (0,19,-5) box (-4,-4,-6) 8x6x6.
- Legs, all box 10x2x2 (uv(40,0)), origin (-1,-1,-1) for the right side, origin (-9,-1,-1) for mirrored ones. Start rotations (x,y,z):
  - Leg6 pivot (4,21,-4), start (0, 16 deg, 20 deg). Leg5 pivot (-4,21,-4), mirror, start (0,-16,-20).
  - Leg4 pivot (4,21,-1), start (0,-16,20). Leg3 pivot (-4,21,-1), mirror, start (0,16,-20).
  - Leg2 pivot (4,21,4), start (0,-40,20). Leg1 pivot (-4,21,4), mirror, start (0,40,-20).
- Jaws: jaw1a child of head, uv(0,0) pivot (-3,0,-6) box (0,0,-2) 1x1x2, start x = 20 deg. jaw1b child of jaw1a, uv(0,0) pivot (0,0,-2) box (0,0,0) 1x1x2, start y = 90 deg. jaw2a child of head, uv(0,0) pivot (3,0,-6) box (-1,0,-2) 1x1x2, start x = 20 deg. jaw2b child of jaw2a, uv(0,0) pivot (0,0,-2) box (0,0,-2) 1x1x2, start y = 90 deg.
- antenna1: child of head, uv(42,4) pivot (1,-3,-5) box (0,-0.5,-0.5) 10x1x1, start (0,60 deg,-17 deg). antenna2: pivot (-1,-3,-5), same box, start (0,120 deg,17 deg).
- eye1: child of head, uv(15,12) pivot (-3,-2,-5) box (-1.5,-1.5,-1.5) 3x3x3. eye2: pivot (3,-2,-5), same.
- Animation: head yaw = look yaw rad, pitch = look pitch rad. Base z (roll) per leg: Leg1 -0.28559935, Leg2 +0.28559935, Leg3 -0.2116 (x0.74), Leg4 +0.2116, Leg5 -0.28559935, Leg6 +0.28559935. Base y per leg: Leg1 +45 deg, Leg2 -45, Leg3 +22.5, Leg4 -22.5, Leg5 -45, Leg6 +45.
  - Swing with s, amp: v1 = -cos(s*1.3324)*0.4*amp; v2 = -cos(s*1.3324+pi)*0.4*amp; v3 = -cos(s*1.3324+3pi/2)*0.4*amp; w1 = |sin(s*0.6662)|*0.4*amp; w2 = |sin(s*0.6662+pi)|*0.4*amp; w3 = |sin(s*0.6662+3pi/2)|*0.4*amp.
  - Leg1 y += v1, Leg2 y -= v1, Leg3 y += v2, Leg4 y -= v2, Leg5 y += v3, Leg6 y -= v3. Leg1 z += w1, Leg2 z -= w1, Leg3 z += w2, Leg4 z -= w2, Leg5 z += w3, Leg6 z -= w3.

## SlimeBeetle (ModelTFSlimeBeetle, base axa, texture 64x64)
- Two render passes: base (renderPassModel false) draws head, RearEnd, legs, connector1, tail1 with slimeCenter inside; the slime pass (true) draws tail1 only, with slimeCube inside.
- connector1: uv(0,12) pivot (0,19,-4) box (-3,-3,-1) 6x6x1. RearEnd: uv(31,6) pivot (0,18,7) box (-4,-11,-4) 8x10x8, start x = pi/2.
- Legs: same pattern as FireBeetle, box 10x2x2, pivots with x = +/-2 (Leg6 (2,21,-4), Leg5 (-2,21,-4), Leg4 (2,21,-1), Leg3 (-2,21,-1), Leg2 (2,21,4), Leg1 (-2,21,4)), same start rotations and same mirror pattern.
- head: uv(0,0) pivot (0,19,-5) box (-4,-4,-6) 8x6x6. antenna1/2: uv(38,4) box (0,-0.5,-0.5) 12x1x1, same pivots and rotations as FireBeetle. eye1/2: as FireBeetle. mouth: child of head, uv(17,12) pivot (0,1,-6) box (-1,-1,-1) 2x2x1.
- tail1: uv(0,20) pivot (0,19,9) box (-3,-3,-3) 6x6x6. tail2: child of tail1, uv(0,20) pivot (0,-3,2) box (-3,-6,-3) 6x6x6.
- slimeCube (slime pass): child of tail2, uv(0,40) pivot (0,-6,0) box (-6,-12,-9) 12x12x12.
- slimeCenter (base pass): child of tail2, uv(32,24) pivot (0,-6,0) box (-4,-10,-7) 8x8x8.
- Animation: head as FireBeetle. Legs as FireBeetle. tail1.x = cos(t*0.3335)*0.15; tail2.x = cos(t*0.4445)*0.2; slimeCube.x = cos(t*0.5555)*0.25; slimeCenter.x = cos(t*0.5555 + 0.25)*0.25.

## PinchBeetle (ModelTFPinchBeetle, base axa, texture 64x32)
- thorax, connector1, connector2, legs, head, antennas, eyes: as FireBeetle, except RearEnd uv(28,14) box (-5,-9,-4) 10x10x8, pivot (0,18,7), start x = pi/2.
- jaw1a: child of head, uv(40,6) pivot (-3,1,-6) box (-1,-1,-1.5) 8x2x3, start y = 151 deg (2.635447).
- jaw1b: child of jaw1a, uv(40,10) pivot (7,0,0) box (-1,-1,-1) 10x2x2, start y = -60 deg.
- jaw2a: child of head, uv(40,6) pivot (3,1,-6) box (-1,-1,-1.5) 8x2x3, start y = 31 deg (0.541052).
- jaw2b: child of jaw2a, uv(40,10) pivot (7,0,0) box (-1,-1,-1) 10x2x2, start y = 60 deg.
- Teeth, each uv(0,0), box 2x1x1: tooth1a child of jaw1b, box (0,-0.5,0), pivot (9,0,0), start y = -30 deg. tooth1b child of jaw1b, box (-2.5,-0.5,0), pivot (6,0,0), start y = 90 deg. tooth1c child of jaw1b, box (-2.5,-0.5,0), pivot (3,0,0), start y = 90 deg. tooth2a child of jaw2b, box (0,-0.5,-1), pivot (9,0,0), start y = 30 deg. tooth2b child of jaw2b, box (-2.5,-0.5,-1), pivot (6,0,0), start y = -90 deg. tooth2c child of jaw2b, box (-2.5,-0.5,-1), pivot (3,0,0), start y = -90 deg.
- Animation: head and legs as FireBeetle. Jaws: if the beetle has no held target, jaw1a y = 170 deg, jaw2a y = 20 deg; if it has one, jaw1a y = 135 deg, jaw2a y = 45 deg. Meaning of the target field: unverified.

## Renderers, textures, scale, shadow, extra passes
- Read: RenderTFBird (raven, tiny bird), RenderTFTowerGhast (ghast: body scale by a stretch value, xz = (ghastScale + 1/s)/2, y = (ghastScale + s)/2, s = clamp(age-based value)/20 passed through 1/(s^5*2+1); the ghastScale is set at registration: unverified), RenderTFTowerGolem, RenderTFSlimeBeetle (two passes), RenderTFWraith (texture /twilightforest/ghost.png), RenderTFTinyFirefly (texture /twilightforest/firefly-tiny.png, quad scale 0.0625*size).
- Unverified: texture file for every other model (the entity classes or the client proxy hold them), render scale numbers and shadow sizes (the constructor's float argument is set at registration, not read here). Pending a read of the client proxy registration.

