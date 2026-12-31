# tconstruct, part other5 (partial: weaponry read; the rest listed as not read)

Source: TConstruct 1.7.10 build 991 (decompiled tree, one version only). Read this pass: the weapon, ammo, projectile base, bow base, throwing weapon, bolt entity, ammo-slot overlay, crosshair type and the crosshair overlay outline. Not read in this pass: see the last section.

## Weaponry: how a ranged weapon works

Every ranged weapon is a tool whose stats come from its parts (`DrawSpeed` for draw time, `FlightSpeed` for launch speed, `TotalDurability`, `Unbreaking`, `Throwing` for a thrown weapon's windup).

- **Draw.** Holding right-click winds the weapon up. Windup progress is held time divided by the weapon's draw time, capped at 1.0. A weapon with no draw time (windup 0) cannot be drawn and is not used.
- **Minimum draw.** Releasing before the weapon's minimum windup does nothing: no shot, no ammo spent, no durability lost. Minimum is 0.5 for the bows and 0.6 for the throwing knife. The javelin's and shuriken's minimum is not read in this pass.
- **Accuracy.** A spread value runs from the weapon's minimum accuracy (at zero draw) to its maximum accuracy (at full draw): accuracy = min - (min - max) x progress. Lower is tighter.
- **Speed.** Launch speed = the part's flight speed x progress for the bows. Throwing weapons use a fixed speed (javelin 2.0, throwing knife 2.2, shuriken 1.9).
- **Durability.** Each shot costs 1 durability with chance 1 - Unbreaking/10 (so Unbreaking 10 never costs). A weapon at 0 durability breaks and can be repaired; it never vanishes.
- **Zoom.** The view zooms while drawn (short bow 1.2, long bow 1.7, javelin 1.5).

### Shortbow
- Draw time from the limbs; minimum draw 0.5; accuracy fixed at 1.0 (no change while drawn); zoom 1.2.
- Fires arrows or bolts (Tinker ammo or vanilla arrows) from the inventory.
- Full draw adds a critical flag on the arrow.

### Longbow
- Same ammo and draw rules as the shortbow. Accuracy starts at 7.5 at zero draw and tightens to 3.33 at full draw. Zoom 1.7.

### Crossbow
- Uses the bow base with the crossbow body and limb parts (their draw time and speed come from the parts). Its Java-side behaviour (bolt ammo, reload, zoom) is in the Crossbow section of the item contract, not read in this pass.

### Ammunition (arrows, bolts, glass arrows)
- Ammo count is stored on the ammo stack. Its cap = ceil(total durability x ammo modifier), at least 1. Default ammo modifier 1.0 for arrows and bolts; javelin 0.2.
- Adding ammo fills the stack up to the cap; the overflow is handed back (refill by the pick-up path).
- Each shot takes 1 from the stack's count. The stack stays in the inventory at 0; it is not deleted by a shot (vanilla arrows are removed from the slot instead).
- Search order for a bow: Tinker ammo in the hotbar, then vanilla arrows in the hotbar, then Tinker ammo in the rest of the inventory, then vanilla arrows in the rest. A bow with the Infinity enchantment (or in creative) fires without ammo, and with no ammo found it does not draw.
- Bolts are Tinker ammo for the crossbow, stick like arrows, hit with 1.5x armour penetration and play the bow hit sound. Hitbox 0.3 blocks.
- Glass arrows are arrow ammo with a glass head (same rules).

### Ammo overlay (screen)
- While a ranged weapon is in the main hand and ammo for it is in the hotbar, the hotbar slot holding the first matching ammo gets a translucent highlight box (16x16, drawn behind the slot). Nothing is drawn with no ammo or the ammo outside the hotbar.

### Crosshair
- Each ranged weapon picks one of four crosshair styles: square, tip, weird, spike. The overlay draws the style's pieces around the centre, spread by the current accuracy, so the player sees the spread shrink as the draw grows. Textures are the Tinker crosshair sheets (Crosshair, Crosshair2, Crosshair3, Crosshair4).

### Javelin
- Throwing weapon, windup 17 ticks, minimum accuracy 2.5, maximum 0.5, speed 2.0, ammo modifier 0.2. Its windup progress follows a two-part curve over a fifth of the windup time (exact curve in the javelin's feature attributes). Left-clicking an entity with it hits it in melee.

### Throwing knife
- Windup 15 ticks, minimum windup progress 0.6, accuracy 10.0 at zero windup to 1.0 at full, speed 2.2. Uses the shared throwing windup.

### Shuriken
- Windup is instant (progress 1.0); accuracy 0 (perfect); speed 1.9; damage modifier 1.2; has extra durability parts (handle, accessory, extra) so it can wear on three parts.

### Thrown projectiles (entities)
- Arrow (vanilla-style arrow with Tinker stats), bolt (see above), javelin, shuriken and throwing knife each have an entity with its own renderer. Javelin and shuriken renderers are the shared projectile renderer.

## Not read in this pass (open, own pass needed)

- The crafting station, pattern chest and stencil table (they are not in this part's file list; the map lists them with the blocks pass).
- Tool look (how a tool's layers and colours compose): FancyItemRender, FrypanRender, TableRender, the tool proxies and TinkerTools are in this part's list but were not read.
- World items, slime and soil items, drops, plants (world item and block classes in this list, and the world, network, util and config classes): not read.
- Weapon item renderers (bow, crossbow, javelin, knife) and the recipe for the alternate bolt.

Decisions made here: an empty ammo stack stays in its slot at count 0 (as the original does); the overlay highlight covers hotbar slots only (as the original does).
