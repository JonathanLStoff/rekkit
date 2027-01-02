# Blood Magic alchemy part (spec-writer pass, partial)

Source: BloodMagic-1.7.10-1.3.3-17, root WayofTime.alchemicalWizardry. Read: TEWritingTable (update, helpers), AlchemyRecipe, AlchemyRecipeRegistry, AlchemicalWizardry registrations (recipes lines 1150-1978, potions 2571-2675, reagent registries 3051-3103), ReagentRegistry (initReagents), TEAlchemicCalcinator (tickProgress), TEReagentConduit (class header), AlchemyFlask (tooltip only), AlchemyPotionHelper (getPotionEffect), CombinedPotionRegistry (getResultantPotion), PotionSoulFray, AlchemicalPotionCreationHandler (outline).

## Alchemic chemistry set (TEWritingTable, block writing table)
- Slots (sizeInv 7): 0 = blood orb, 1-5 = recipe inputs, 6 = output. Side DOWN exposes only slot 6 for extraction; other sides expose 0-5.
- Crafting: progress needed 100 ticks. Each tick LP is syphoned from the orb network (amountUsed x speed), progress += speed. Speed is 1, or 5 while accelerationTime > 0.
- Recipe match: AlchemyRecipe.doesRecipeMatch. Orb level must be >= recipe tier. Inputs are unordered; each recipe slot needs a distinct input with the same item and meta (meta 32767 = any). A block input never matches a non-block recipe item. Recipes shorter than 5 pad with null.
- Output: if slot 6 is empty, it gets the result. If slot 6 holds the same item and has room, the count adds up. Inputs are consumed one each (container items return their container).
- Potion branches (checked before the recipe branch): flask + registered ingredient + catalyst (power/lengthening, 100 ticks, consumes flask, ingredient, catalyst, sets concentration or duration factor by catalyst level); flask + ingredient + binding agent (success roll with the agent's rate, failure explodes at flask position with power 2.0, no block damage); blank slate + flask (sets throwable); filling agent + flask (reduces flask damage by the agent's fill amount); flask + combination catalyst (CombinedPotionRegistry).
- Recipes: see alchemy.json "alchemy_recipes" (all 59). The first registered recipe whose inputs are present wins, extra inputs are allowed: soul sand (3 sand, water bucket, weak blood shard) is registered before clay balls (sand, water bucket).

## Alchemy potions (flask, agents, catalysts)
- Flask: AlchemyFlask item; NBT holds a list of AlchemyPotionHelper (potionID, tickDuration, concentration, durationFactor).
- Effect duration = tickDuration x 0.5^concentration x 2.6666667^durationFactor; amplifier = concentration. Instant health/harm (vanilla 6 and 7) use duration 1.
- Combined flask effect: duration = average of both scaled durations, amplifier = average concentration.
- Ingredient -> effect (AlchemicalPotionCreationHandler.addPotion, initAlchemyPotionRecipes): see "features" entry alchemy_potion_ingredients.
- Catalysts: isConcentration picks power (concentration) or lengthening (duration factor); catalyst level value not read.
- Binding agent success rate, filling agent fill amounts, combination catalyst: the agent classes were not read (not read).

## Custom potion effects (common/potion)
- 17 Potion subclasses, constructor (id, isBadEffect, iconIndex). Registration in AlchemicalWizardry preInit (lines ~1106-1117). Ids come from BloodMagicConfiguration "Potion ID" defaults: Drowning 100, Flight 104, SoulFray 111. Other defaults not read.
- SoulFray: each tick clears curative items. Its effect on the player (AlchemicalWizardryEventHooks line 156) subtracts 0.25 x (1 + level) from a value not read further.
- Flight: AlchemicalWizardryEventHooks line 497 checks it; RitualEffectFlight applies it for 600 ticks (with aether) or 20 ticks.
- The other 14 potions: ids, names and event logic not read.

## Reagents (api/alchemy/energy)
- 15 reagents, each created with a colour (ReagentRegistry.initReagents): sanctus 255,255,0; incendium 255,0,0; aquasalus 0,0,255; magicales 150,0,146; aether 105,223,86; crepitous 145,145,145; crystallos 135,255,231; terrae 147,48,13; tenebrae 86,86,86; offensa 126,0,0; praesidium 135,135,135; orbisTerrae 32,94,14; virtus 180,0,0; reductus 20,93,2; potentia 64,81,208.
- Item -> reagent (initReagentRegistries): each listed item gives 1000 units. Items: see alchemy.json "reagent_sources".
- Alchemic calcinator (TEAlchemicCalcinator): LP per tick 10 from the orb in slot 0; 200 ticks per reagent unit; input slot 1; fills a 2000-unit buffer tank; buffer transfer rate 20 (not checked further). Reagent conduit base class: 2 tanks x 2000, tick rate 20, max 5 connections, colour is averaged over tanks.
- Crystal belljar (TEBellJar), alchemy relay, reagent conduit link rules: not read beyond the class header.

## Hazards and hooks
- Writing table syphons LP every tick while crafting: if the orb network is empty the craft stalls (no error).
- Potion failure explodes the flask position (power 2.0).
- No hooks outside Horizon defaults identified.

## Gap fills (spec-writer, alchemy-gaps pass)
- Custom potions: all 17 read from AlchemicalWizardryEventHooks and the potion classes (all 17 classes are empty: ctor and func_76399_b only). Per-level numbers are in alchemy.json "effects". Inhibit, Demon Cloak and the client-side Deaf action are not read further.
- Agents: binding success 0.4^n (weak) and 0.65^n (standard), n = potion effects in the flask. Failure chance = 1 - rate; failure consumes flask, ingredient and agent and explodes power 2.0 at (x, y+1, z), entity null. Filling amounts by n: see alchemy.json "filling_agents".
- Crystal belljar: BlockBelljar -> TEBellJar, 1 tank 16000, 1 connection, redstone output 15 x amount / capacity.
- Alchemy relay: BlockReagentConduit -> TEReagentConduit, 2 x 2000, 20 units per tick, stops when redstone-powered. Tank segmenter and destination clearer read; the item that creates links (alchemic router) not read.
- Recipe counts read: cracked_runic_plate 2, imbued_runic_plate 1, soul_runic_plate 1, complex_spell_crystal 1. runic_plate still "not read".
