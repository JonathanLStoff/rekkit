# Twilight Forust outline part K2: model geometry (models and renderers)

Units: model pixels (1/16 block). Rotation in radians unless said. Pivot = setRotationPoint. Box = (x, y, z) origin, (w, h, d) size. "UV" = texture offset. "Inflate" = extra grow passed to render. Texture size is set per model. Animation factors are exact.
Field note: in these sources the model renderer exposes rotation X/Y/Z as separate fields, pivot as the three-value setter, and render(scale) as the draw call. Mirror flag is the "mirror" boolean set by the mirrored model.

## 1. ModelNaga (class ModelTFNaga, base model renderer)
- Texture size: unverified (set in the superclass; not in the 1-200 lines read). Texture path: unverified (not found in RenderTFNaga lines 1-200; it is likely returned by the entity class).
- Parts:
  - head: parent none, pivot (0,0,0), rot (0,0,0), box origin (-8,-12,-8) size (16,16,16), UV (0,0), inflate 0, not mirrored.
  - body: parent none, pivot (0,0,0), rot (0,0,0), box origin (-8,-4,-8) size (16,16,16), UV (0,0), inflate 0, not mirrored.
- Render rule: when the entity is the naga head, the head inflates by scale*2; when it is a naga segment, the body inflates by scale*2; otherwise the head inflates by scale*2. (Only the head and body are drawn; the segment class draws the body.)
- Animation: none in the model. The renderer adds a body-render pass (colour blend pass 2 for hurt/glow, see renderer below).

## 2. ModelLich (class ModelTFLich, biped based, texture 64x64)
- Texture size: 64 x 64. Texture path: unverified (not found in the renderer lines 1-200).
- Parts (pivot, box, UV, inflate):
  - body (the torso): pivot (0,-4,0), box (-4,0,-2) size (8,24,4), UV (8,16). Note: body reads pivot before box in the source; the box is from the model origin; this is the lich's tall robe torso.
  - leg arm right "f": pivot (-5,-2,0), box (-2,-2,-1) size (2,12,2), UV (0,16).
  - arm left "g": mirrored, pivot (5,-2,0), box (-2,-2,-1) size (2,12,2), UV (0,16).
  - head "d" (hat layer, outer): pivot (0,-4,0), box (-4,-12,-4) size (8,8,8), inflate 0.5, UV (32,0).
  - head "c" (inner): pivot (0,-4,0), box (-4,-8,-4) size (8,8,8), inflate 0, UV (0,0).
  - leg right "h": pivot (-2,9.5,0), box (-1,0,-1) size (2,12,2), UV (0,16).
  - leg left "i": mirrored, pivot (2,9.5,0), box (-1,0,-1) size (2,12,2), UV (0,16).
  - collar: pivot (0,-3,-1), box (-6,0,0) size (12,12,1), UV (32,16), rot X 2.164208 (about 124 degrees), Y 0, Z 0.
  - cloak: pivot (0,-4,2.5), box (-6,0,0) size (12,19,1), UV (0,44), rot (0,0,0).
  - shieldBelt: an empty holder; its children are the orbs (below).
- Shield orb (one per shield point, built at run time): box (0.5,-6,-6) size (1,12,12), UV (26,40). Placed at radius 11 around the Y axis at (11,0,0) rotated by i*(360/shields) degrees (converted to radians), each orb's rotation Y = that angle.
- Render rule: the clone (shadow) pass draws the body at scale*1.125; the normal pass draws the body at scale*1.125 and inflates the collar and cloak by scale*1.125 too. Clones are not drawn with collar and cloak. Shield pass: the shield belt inflates by scale*1.125 only when shields > 0.
- Animation (per frame, from the entity's age and time):
  - shield belt rot Y = (age + partialTicks) / 5 (radians).
  - shield belt rot X = sin((age + partialTicks)/5) / 4.
  - shield belt rot Z = cos((age + partialTicks)/5) / 4.
  - Arm rules, with p = swing progress, ogSin = sin(p*pi), otherSin = sin((1 - (1-p)^2)*pi), age = animation age in ticks:
    - arm "f" (right): rot X = -pi/2 - (ogSin*1.2 - otherSin*0.4) + sin(age*0.167)*0.15; rot Y = -(0.1 - ogSin*0.6); rot Z = 0 + cos(age*0.26)*0.15 + 0.05.
    - arm "g" (left): rot X = -pi - (ogSin*1.2 - otherSin*0.4) - sin(age*0.167)*0.15; rot Y = 0.1 - ogSin*0.6; rot Z = 0.5 - (cos(age*0.26)*0.15 + 0.05).
  - Head "c" and hat "d" pivot Y is forced to -4; the legs "h" and "i" pivot Y is forced to 9.5.
- Render pass: the renderer's second pass (pass index 2) draws only clones (alpha 0.8 grey, colour 0.33) or the shield belt; pass 1 is the normal lich body with blend enabled, then the colour resets to white.
- Clean room note: rotation values above are the exact constants used.

## 3. ModelLichMinion (class ModelTFLichMinion, extends a zombie-style biped)
- Geometry: inherits the parent biped model; no own parts. Unverified: the parent model's box list (not in 1-200 lines of this class).
- Tint: when the minion holds an item in the main hand (the check on slot 0 item), the colour is (0.25, 2.0, 0.25) (green, strong). Otherwise (0.5, 1.0, 0.5).
- Render: draws the parent model unchanged in both branches.

## 4. ModelHydra (class ModelTFHydra, base model renderer, texture 512 x 256)
- Texture size: 512 x 256. Texture path: unverified (not in RenderTFHydra lines 1-120; the entity class holds it).
- Named UV offsets (texture atlas rows, pixels): body.body (0,0); leg.main (0,136); leg.toe (184,200); tail.box (128,136); tail.fin (128,200); neck.box (128,136); neck.fin (128,200); head.box (272,0); head.upperlip (272,56); head.fin (128,200); jaw.jaw (272,92); frill.frill (272,200).
- Parts:
  - body: pivot (0,-12,0), rot X 1.22173 (70 degrees), box (-48,0,0) size (96,96,40), UV (0,0).
  - leg1 (right): pivot (48,-24,0), box main (-16,0,-16) size (32,48,32), UV (0,136). Toes at (-20,40,-20), (-4,40,-22), (12,40,-20), each size (8,8,8), UV (184,200).
  - leg2 (left): pivot (-48,-24,0), mirrored, same boxes and toes.
  - tail1: pivot (0,6,108), box (-16,-16,-16) size (32,32,32), UV (128,136); fin (-2,-28,-11) size (4,24,24), UV (128,200).
  - tail2: pivot (0,7,142), same boxes. tail3: pivot (0,8,176), same boxes. tail4: pivot (0,8,210), same boxes.
  - neck1a: pivot (0,-48,16); neck1b: pivot (0,-68,0); neck1c: pivot (0,-93,-14); neck1d: pivot (0,-116,-37). Each: box (-16,-16,-16) size (32,32,32), UV (128,136); fin (-2,-23,0) size (4,24,24), UV (128,200).
  - head1: pivot (0,-128,-53); box (-16,-14,-32) size (32,24,32), UV (272,0); upperlip (-15,-2,-56) size (30,12,24), UV (272,56); fin (-2,-30,-12) size (4,24,24), UV (128,200).
  - jaw1: pivot (0,10,-4) on head1; box (-15,0,-48) size (30,8,48), UV (272,92).
  - frill1: pivot (0,0,-10) on head1; box (-24,-40,0) size (48,48,4), UV (272,200); rot X -pi/6 (-0.5236).
  - neck2a: pivot (48,-48,16); neck2b: pivot (71,-68,0); neck2c: pivot (96,-93,-14); neck2d: pivot (108,-116,-37). Same boxes as neck1 (neck2a box depth 32; neck3a box depth 31).
  - head2: pivot (108,-128,-53) same head boxes; jaw2 and frill2 as head1 (frill rot X -pi/6).
  - neck3a: pivot (-48,-48,16); neck3b: pivot (-71,-43,0); neck3c: pivot (-96,-33,-14); neck3d: pivot (-108,-24,-37).
  - head3: pivot (-108,-24,-53) same head boxes; jaw3 rot X 0.125; frill3 rot X -pi/6.
- Render rule: the entity draws body, leg1, leg2, tail1-tail4 each with inflate = scale. Heads and necks are drawn by their own models (see the head model below).
- Animation:
  - leg1 rot X = cos(limbSwing*0.6662) * 1.4 * limbSwingAmount. leg2 rot X = cos(limbSwing*0.6662 + pi) * 1.4 * limbSwingAmount. Leg rot Y and rot Z are 0.
  - Head yaw for each head part: rot Y = (headYaw - bodyYaw) in radians (the difference of the lerped values, with partial ticks); rot X = lerped pitch in radians.
  - Mouth: rot X of the head is reduced by mouthOpen * (pi/12); jaw rot X = mouthOpen * (pi/3). Trophy pose: head rot Y = 0, rot X = 0, then the same mouth formula.
  - Neck and tail segments have no rotation in this model; they are placed by the entity's segment positions. Unverified how the segments are angled in the renderer.

## 5. ModelHydraHead (class ModelTFHydraHead, texture 512 x 256)
- Texture size: 512 x 256. Texture path: unverified.
- Named UV offsets: head.box (272,0); head.upperlip (272,56); head.rearjaw (272,132); head.fin (128,200); head.fang1/fang2 (272,156); head.teeth (280,156); head.teeth2 and teeth3 (280,160); jaw.jaw (272,92); jaw.fang1/fang2 (272,156); jaw.teeth (280,156); jaw.teeth2/teeth3 (280,160); frill.frill (272,200).
- Parts:
  - head: pivot (0,0,0); box (-16,-14,-32) size (32,24,32), UV (272,0); upperlip (-15,-2,-56) size (30,12,24), UV (272,56); rearjaw (-15,10,-20) size (30,8,16), UV (272,132); fin (-2,-30,-12) size (4,24,24), UV (128,200); fang1 (-12,10,-49) size (2,5,2), UV (272,156); fang2 (10,10,-49) size (2,5,2), UV (272,156); teeth (-8,9,-49) size (16,2,2), UV (280,156); teeth2 (-10,9,-45) size (2,2,16), UV (280,160); teeth3 (8,9,-45) size (2,2,16), UV (280,160).
  - jaw: pivot (0,10,-20) on head; box (-15,0,-32) size (30,8,32), UV (272,92); fang1 (-10,-5,-29) size (2,5,2); fang2 (8,-5,-29) size (2,5,2); teeth (-8,-1,-29) size (16,2,2); teeth2 (-10,-1,-25) size (2,2,16); teeth3 (8,-1,-25) size (2,2,16).
  - frill: pivot (0,0,-14) on head; box (-24,-40,0) size (48,48,4), UV (272,200); rot X -pi/6.
- Render: the head part draws with inflate scale; the jaw is a child of head.
- Animation: head rot Y = yaw (radians) from the lerped head yaw; head rot X = lerped pitch (radians) minus mouthOpen*(pi/12); jaw rot X = mouthOpen*(pi/3). Trophy pose: same with yaw and pitch zero.

## 6. ModelHydraNeck (class ModelTFHydraNeck, texture 512 x 256)
- Named UV: neck.box (128,136); neck.fin (128,200).
- Parts: neck pivot (0,0,0); box (-16,-16,-16) size (32,32,32), UV (128,136); fin (-2,-23,0) size (4,24,24), UV (128,200).
- Animation: rot Y = f3 / (180/pi) (yaw in radians), rot X = f4 / (180/pi) (pitch in radians). Inflate = scale.

## 7. ModelHydraMortar (class ModelTFHydraMortar, texture 32 x 32)
- Texture path: unverified.
- Single part box: pivot (0,0,0); box (-4,0,-4) size (8,8,8), UV (0,0), inflate 0. Render only (no animation).

## 8. ModelMinoshroom (class ModelTFMinoshroom, extends a quadruped base, texture 128 x 32)
- Texture size: 128 x 32. Texture path: unverified.
- Parts (pivot, box, UV):
  - head (field c): pivot (0,-6,-9); box (-4,-8,-4) size (8,8,8), UV (0,0). Children: horn1a, horn2a, snout.
  - body: pivot (0,5,2); rot X pi/2 (1.570796); box (-6,-10,-7) size (12,18,10), UV (18,4).
  - leg1 (front right): pivot (-3,12,7); box (-3,0,-2) size (4,12,4), UV (0,16).
  - leg2 (front left): pivot (3,12,7); box (-1,0,-2) size (4,12,4), UV (0,16).
  - leg3 (back right): pivot (-3,12,-5); box (-3,0,-3) size (4,12,4), UV (0,16).
  - leg4 (back left): pivot (3,12,-5); box (-1,0,-3) size (4,12,4), UV (0,16).
  - udders: pivot (0,14,6); rot X pi/2; box (-2,-3,0) size (4,6,2), UV (52,0).
  - part e (mane or neck piece, role unverified): pivot (0,-6,-9); box (-4,0,-2.5) size (8,12,5), UV (64,0).
  - part g (right ear, mirrored): pivot (5,-4,-9); box (-1,-2,-2) size (4,12,4), UV (90,0).
  - part f (left ear): pivot (-5,-4,-9); box (-3,-2,-2) size (4,12,4), UV (90,0).
  - horn1a (child of head): pivot (4,-6,0); box (0,-1,-1) size (3,2,2), UV (24,0); rot Y pi/12.
  - horn1b (child of horn1a): pivot (2.75,0,0); box (-1,-4,-1) size (2,4,2), UV (24,2); rot X pi/6, rot Y -pi/6.
  - horn2a (child of head): pivot (-4,-6,0); box (-3,-1,-1) size (3,2,2), UV (24,0); rot Y -pi/12.
  - horn2b (child of horn2a): pivot (-2.75,0,0); box (-1,-4,-1) size (2,4,2), UV (24,2); rot X pi/6, rot Y pi/6.
  - snout (child of head): pivot (0,-2,-4); box (-2,-1,-1) size (4,3,1), UV (9,12).
- Render: every part draws with inflate = scale; horns and snout are children of the head.
- Animation:
  - head rot Y = headYaw (radians), rot X = headPitch (radians).
  - leg1 and leg4 rot X = cos(swing*0.6662) * 1.4 * amount; leg2 and leg3 rot X = cos(swing*0.6662 + pi) * 1.4 * amount. Leg rot Y and Z = 0. Body rot X = pi/2 (fixed).
  - Ear swing: ear f rot X = cos(swing*0.6662 + pi) * 2.0 * amount * 0.5; ear g rot X = cos(swing*0.6662) * 2.0 * amount * 0.5. Ear rot Z = base 0 + cos(age*0.09)*0.05 + 0.05 (f) and minus the same term (g). Ear rot X adds sin(age*0.067)*0.05 (f) and subtracts it (g).
  - If a state flag l is set, ear g rot X = g.rot X * 0.5 - (pi/10) * l. If flag m is set, ear f rot X = f.rot X * 0.5 - (pi/10) * m. (Flags l and m are the two sides' attack or hurt values; unverified names.)
  - Trophy or sitting pose (flag o): ear rot Z = 0, ear rot Y = -(0.1) + head yaw, other ear rot Y = 0.1 + head yaw + 0.4, ear rot X = -pi/2 + head pitch.

## 9. ModelQuestRam (class ModelTFQuestRam, texture 128 x 128)
- Texture path: unverified. Named UV rows: head.head (0,70); head.horn1a (0,94); horn1b (20,96); horn1c (34,95); horn1d (46,98); horn1e (58,95); horn1f (76,95); horn1g (88,97).
- Parts (pivot, box, UV, inflate 0 unless said):
  - frontbody: pivot (0,-1,2); box (-9,-7.5,-15) size (18,15,15), UV (0,0).
  - rearbody: pivot (0,-1,4); box (-9,-7.5,0) size (18,15,15), UV (0,30). Its pivot Z is changed at run time (see below).
  - leg1 (front right): pivot (-6,2,13); box (-3,10,-3) size (6,12,6), UV (66,0). leg2 (front left): pivot (6,2,13), same box and UV.
  - haunch1: pivot (-6,2,13); box (-3.5,0,-6) size (7,10,10), UV (90,0). haunch2: pivot (6,2,13), same.
  - leg3 (back right): pivot (-6,1,-8); box (-3,10,-3) size (6,13,6), UV (66,18). leg4 (back left): pivot (6,1,-8), same.
  - haunch3: pivot (-6,1,-8); box (-3.5,0,-4) size (7,10,7), UV (90,20). haunch4: pivot (6,1,-8), same.
  - neck: pivot (0,-8,-7); rot X pi/12; box (-5.5,-8,-8) size (11,14,12), UV (66,37).
  - head: pivot (0,-13,-5). Box head (-6,-4.5,-15) size (12,9,15), UV (0,70). Horn sets (each set has seven boxes, UV rows above): mirrored pair at x = +5 side and x = -9 side. Right set boxes: (5,-9,-7) 4x4x6; (7,-8,-2) 3x4x4; (8,-6,0) 3x6x3; (9.5,-2,-2) 3x3x3; (11,0,-7) 3x3x6; (12,-4,-9) 3x6x3; (13,-6,-7) 3x3x4. Left set: same sizes at x = -9, -10, -11, -12.5, -14, -15, -16.
  - nose (child of head): pivot (0,-7,-1); box (-5.5,-5,-13) size (11,9,12), UV (54,73); rot X pi/6.
  - segments (16 slots, one per dye colour): each box (-9,-7.5,0) size (18,15,2), UV (0,104), pivot (0,-1,2) on the body. Only enabled ones draw.
- Render: parts draw with inflate = scale. Each enabled segment is tinted by its dye colour (per-colour values from a 16-entry colour table; values unverified).
- Animation:
  - head rot Y = yaw (radians); head rot X = pitch (radians); neck rot Y = head rot Y.
  - leg1 and leg4 rot X = cos(swing*0.6662) * 1.4 * amount * 0.5; leg2 and leg3 rot X = cos(swing*0.6662 + pi) * 1.4 * amount * 0.5. Each haunch copies its leg's rot X.
- Wool colour logic (set when the entity's colours change): count = number of colours set. rearbody pivot Z = 2 + 2*count; leg1, leg2, haunch1, haunch2 pivot Z = 11 + 2*count. Colour order used to place segments: [0, 8, 7, 15, 14, 1, 4, 5, 13, 3, 9, 11, 10, 2, 6, 12]. Walk the order: for each colour present, enable its segment and set its pivot Z to the running offset (starts at 2, +2 per present colour); absent colours are disabled.

## 10. ModelGhast (class ModelTFGhast, the ur-ghast body, texture size not set in this class: unverified)
- Body: pivot (0,8,0) (body pivot Y = 24 - 16); box (-8,-8,-8) size (16,16,16), UV (0,0).
- Tentacles: 9 parts, each a child of body. Box (-1,0,-1) size (2,L,2), UV (0,0), where L = nextInt(7)+8 from a fixed Random seeded with 1660 (so lengths are fixed per model; generated in order i = 0..8). Pivot: x = ((i%3 - (i/3)%2*0.5 + 0.25)/2*2 - 1)*5; z = ((i/3)/2*2 - 1)*5 with integer i/3 divided as a float by 2; y = 7 (= 23 - 16).
- Render: body draws with inflate = scale; tentacles draw as children.
- Animation: each tentacle rot X = 0.2*sin(age*0.3 + i) + 0.4. Body rot X = pitch (radians), rot Y = yaw (radians).
- Scale by state and textures: handled by the renderer (see renderer section; not done).

## 11. Renderers

- RenderTFNaga: plain living-model renderer, shadow size is the constructor's value (unverified number). Extra call after the draw: a head or segment helper (unverified; not in source lines read).
- RenderTFLich: uses the lich model with a boolean (special) pass. Pass index 2 (the clone/shield pass): clone draws at grey colour 0.33 with alpha 0.8, blend on (src alpha, one minus src alpha); if the lich has a non-zero hurt timer (lich.ab > 0) the hurt/glow helper runs; colour then resets to white and returns pass 1. Non-clone pass returns 1; any other pass returns 0.
- RenderTFHydra: living renderer, the model's pre-render scale is 0 (no pre-render scaling); after draw, one helper call on the hydra (unverified). Texture path: unverified (not in lines read).
- RenderTFMinoshroom: after the normal draw, renders equipped items from the terrain sheet ("/terrain.png"). Mushroom blocks are red mushroom (amq.aj). Items:
  - Back mushroom pair: scale Y by -1, translate (0.2, 0.375, 0.5), rot Y 42 degrees, draw block; translate (0.1, 0, -0.6), rot Y 42, draw block again.
  - Head mushroom: scale Y by -1, the head part's pivot offset of 0.0625 applied to the head model, translate (0, 1, 0), rot Y 12 degrees, draw block.
  - Culling turned on for these draws and off afterwards.
- RenderTFQuestRam: living renderer with shadow size 1.0. Overlay pass 0 returns -1 (skip); pass index 1 draws the line overlay texture "/twilightforest/questram_lines.png" with blend (src alpha, one) and the alpha test off, scale 1.025 on all axes, full-brightness light (lightmap 240,240), then returns 1.
- RenderTFTowerGhast: scale before draw. Let t = (prevHurt + (hurt - prevHurt)*partial)/20, clamped to >= 0; s = 1/(2*t^5 + 1). Y scale = (base + s)/2; X and Z scale = (base + 1/s)/2. Base = 8.0 by default; the second constructor takes a base. Colour reset to white.
- RenderTFCharm (charm effect): a billboard quad for the item icon. Translate to the entity, scale 0.5, sheet "/twilightforest/items.png". Icon cell = index mod 16 and index div 16 on a 16 x 16 grid (16-pixel cells). The index is the item's icon index, read at draw time if the charm has an item id > 0. Quad corners: x from -0.5 to 0.5, y from -0.25 to 0.75; rotate by (180 - yaw) about Y and -pitch about X first (billboard).
- RenderTFMoonwormShot: plain renderer, model ModelTFMoonworm drawn at scale 0.075, rotated 90 degrees about (1,0,1); texture "/twilightforest/moonworm.png"; shadow size 0.5.
- Not read: RenderTFHydraHead, RenderTFHydraMortar (texture and scale), TileEntityTFTrophyRenderer, TileEntityTFCicadaRenderer, TileEntityTFFireflyRenderer, TileEntityTFMoonwormRenderer, RenderTFTowerGhast texture path. Unverified.

## Summary
- Models done: Naga, Lich, LichMinion (partial), Hydra, HydraHead, HydraNeck, HydraMortar, Minoshroom, QuestRam, Ghast.
- Renderers done: Naga, Lich, Hydra, Minoshroom, QuestRam, TowerGhast, Charm, MoonwormShot. Not done: RenderTFHydraHead, RenderTFHydraMortar, the four TileEntity renderers (trophy, cicada, firefly, moonworm).
- Texture file paths inside the jar: only the four sheet paths above are confirmed (items.png, moonworm.png, questram_lines.png, terrain.png). Everything else is unverified.
- Unclear: ModelLichMinion parent geometry; minoshroom parts e/f/g and the flags l and m; hydra neck placement; ghast texture size; tint table for the quest ram wool colours.
## 11. Renderers and TileEntity renderers: not done.

<!-- END PART -->
