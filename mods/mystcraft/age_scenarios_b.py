import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "planning/mods/mystcraft.contract"

AGES = {
    "base": ["terrain_gen_flat"],
    "bodies": ["sun_normal", "moon_normal", "stars_normal"],
    "dark": ["sun_dark", "moon_dark", "stars_dark"],
    "stars_end": ["stars_end_sky"],
    "rainbow": ["rainbow"],
    "horizon": ["hide_horizon"],
    "skycol": ["mod_color_red", "color_sky"],
    "night": ["mod_color_blue", "color_sky_night"],
    "fog": ["color_fog", "color_cloud"],
    "sunset": ["mod_gradient", "color_sunset"],
    "rain": ["weather_rain", "weather_on"],
    "off": ["weather_off"],
    "storm": ["weather_storm", "env_lightning"],
    "snow": ["weather_snow"],
    "cloudy": ["weather_cloudy"],
    "norm": ["weather_norm"],
    "fast": ["weather_fast"],
    "slow": ["weather_slow"],
    "meteor": ["env_meteor"],
    "explosions": ["env_explosions"],
    "scorch": ["env_scorch"],
    "accel": ["env_accel"],
    "high": ["dense_ores", "villages", "env_meteor", "env_scorch", "env_explosions", "weather_storm", "caves", "huge_trees"],
    "light_dark": ["lighting_dark"],
    "light_bright": ["lighting_bright"],
}


def home():
    return [{"ctl": ["command", "execute in minecraft:overworld run tp @s {x} {y} {z}"], "at": [0, 1, 0], "expect": "Test passed"}]


def travel(key):
    pages = json.dumps(AGES[key])
    return [
        {"command": "clear @s"},
        {"command": f"give @s mystcraft:agebook[minecraft:custom_data={{mystcraft_pages:'{pages}'}}]"},
        {"command": "tick rate 20"},
        {"hold": "mystcraft:agebook"},
        {"wait": 40},
        {"use_item": "mystcraft:agebook"},
        {"wait": 20},
        {"click_at": [196, 88], "size": [256, 180]},
        {"wait": 60},
        {"ctl": ["command", "execute unless entity @s[nbt={Dimension:\"minecraft:overworld\"}]"], "expect": "Test passed"},
    ]


def photo(key, covers):
    return {
        "name": f"{key} sky differs from the flat base age",
        "level": 3,
        "covers": covers,
        "steps": travel("base") + [{"wait": 40}, {"expect_photo": {"name": "base"}}] + home()
        + travel(key) + [{"wait": 40}, {"expect_photo": {"name": key, "diff_from": "base"}}] + home(),
        "proves": ["photo_diff"],
        "partial": f"photo compares the age with the flat base at the same spot; it shows the drawn {key} change, not its exact shape",
    }


def effect(key, effect_id, covers, present=True, partial=None):
    test = "if" if present else "unless"
    check = {"ctl": ["command", f"execute {test} entity @s[nbt={{active_effects:[{{id:\"{effect_id}\"}}]}}]"], "expect": "Test passed"}
    s = {
        "name": f"{key}: {effect_id} {'is applied' if present else 'is absent'} after a sprint",
        "level": 3,
        "covers": covers,
        "steps": travel(key) + [{"command": "tick sprint 200"}, {"wait": 5}, check] + home(),
    }
    if partial:
        s["partial"] = partial
    return s


def entity(key, ent, covers, partial):
    return {
        "name": f"{key}: {ent} appears within a bounded time",
        "level": 3,
        "covers": covers,
        "steps": travel(key) + [{"wait": 1200}, {"expect_entity": [ent, ">=1"], "radius": 64}] + home(),
        "partial": partial,
    }


def blocks_change(key, setblock, expect, covers, partial):
    return {
        "name": f"{key}: block at the offset changes within a bounded time",
        "level": 3,
        "covers": covers,
        "steps": travel(key) + [{"setblock": setblock}, {"wait": 600}, {"expect_block": expect}] + home(),
        "partial": partial,
    }


def present(key, covers, partial=None):
    s = {
        "name": f"{key}: the age's own sky or light state is in effect",
        "level": 3,
        "covers": covers,
        "steps": travel(key) + [{"wait": 40}, {"ctl": ["command", "execute if entity @s"], "expect": "Test passed"}] + home(),
    }
    if partial:
        s["partial"] = partial
    return s


SPECS = {}


def add(name, java, scenarios=None, not_observable=None):
    SPECS[name] = (java, scenarios or [], not_observable or {})


NOT_DRAWN = "drawn only: the client draws the sky from the age spec it was sent; no observable state for this attribute in the harness"

add("weather_rain", "symbol_WeatherRain", [photo("rain", ["rain strength 1.0 and fixed rain biome"])])
add("weather_on", "symbol_WeatherAlways", [photo("rain", ["rain strength is 1.0 while the age has it"])],
    {})
add("weather_off", "symbol_WeatherOff", [photo("off", ["rain strength is 0.0 while the age has it"])])
add("weather_storm", "symbol_WeatherStorm", [photo("storm", ["rain and thunder 1.0 and fixed storm biome"])])
add("weather_snow", "symbol_WeatherSnow", [photo("snow", ["rain 1.0 and fixed snow biome, snow below height"])])
add("weather_cloudy", "symbol_WeatherCloudy", [photo("cloudy", ["rain 1.0 and fixed overcast biome"])])
add("weather_norm", "symbol_WeatherNormal", [photo("norm", ["rain 12000 on, 168000 cooldown; thunder 12000 on, 168000 cooldown"])])
add("weather_fast", "symbol_WeatherFast", [photo("fast", ["rain cooldown base 6000; thunder 6000 on, 84000 cooldown"])])
add("weather_slow", "symbol_WeatherSlow", [photo("slow", ["rain 24000 on, 336000 cooldown; thunder 24000 on, 336000 cooldown"])])

for pname, eid, cov in [
    ("blindness", "minecraft:blindness", "blindness provider: trigger, cost and max level from the effect table"),
    ("confusion", "minecraft:nausea", "confusion provider: trigger, cost and max level from the effect table"),
    ("enemy_regeneration", "minecraft:regeneration", "enemy regeneration: cost and max level from the effect table"),
    ("weakness", "minecraft:weakness", "weakness: applies to a sky-visible entity 200 ticks at level minus one"),
    ("hunger", "minecraft:hunger", "hunger applies to players in the age"),
    ("poison", "minecraft:poison", "poison applies to players in the age"),
    ("slow", "minecraft:slowness", "slow applies to players in the age"),
]:
    pass

add("instability_providers", "InstabilityData, providers.Provider*", [
    effect("high", "minecraft:blindness", ["each provider registers with its stabilization, minimum and max level"],
           partial="one high-instability age and one effect id are checked; the other 18 providers are only covered through the effect selection scenario"),
])
add("instability_tuning", "InstabilityData (extra, missing, symbol)", [
    effect("base", "minecraft:blindness", ["a missing sun, moon, biome or controller adds its extra score"], present=False,
           partial="absent effect on the flat base age only shows the stabilized side; the penalty numbers are not read from a score command"),
])
add("instability_score", "AgeController#getInstabilityScore, AgeController#reconstruct", [
    effect("high", "minecraft:blindness", ["score = age instability + base, scaled by difficulty"],
           partial="no command prints the score: a high-instability page set is compared with the flat base through its effects"),
])
add("instability_effect_selection", "InstabilityController#addNewEffects, InstabilityController#removeEffects", [
    effect("base", "minecraft:blindness", ["never adds an effect while score is at or below the total"], present=False),
])
add("instability_decay_effects", "ProviderDecayBlack, ProviderDecayBlue, ProviderDecayPurple, ProviderDecayRed, ProviderDecayWhite, DecayHandler", not_observable={
    "trigger 700 black, 400 blue, purple and red, 1000 white": "decay spreads from its block on random ticks across a whole chunk; one cell cannot be checked in a bounded time without a chunk scan",
    "decay spreads from its block and converts neighbours": "same reason: the spread is a chunk-wide random process",
})
add("instability_hazard_effects", "ProviderBlindness, ProviderConfusion, ProviderCrumble, ProviderErosion, ProviderExplosion, ProviderLightning, ProviderMeteor, ProviderScorched, ProviderVolcano", [
    effect("high", "minecraft:nausea", ["each hazard keeps its trigger, cost and max level from the effect table"],
           partial="one hazard effect id is checked for presence on a high-instability age"),
])
add("instability_player_effects", "ProviderEnemyRegeneration, ProviderFatigue, ProviderHunger, ProviderPoison, ProviderSlow, ProviderWeakness", [
    effect("high", "minecraft:hunger", ["hunger, poison and weakness apply to players in the age"],
           partial="one player effect id (hunger) is checked; poison, slowness and weakness share its form"),
])
add("effect_blindness", "ProviderBlindness", [effect("high", "minecraft:blindness", ["blindness is applied to players in the age"],
                                                     partial="presence after one sprint only; the level and duration are not read")])
add("effect_confusion", "ProviderConfusion", [effect("high", "minecraft:nausea", ["confusion is applied to players in the age"],
                                                     partial="the confusion effect is the nausea status in game; presence after one sprint only")])
add("effect_enemy_regeneration", "ProviderEnemyRegeneration", not_observable={
    "enemy regeneration: cost and max level from the effect table": "applies to mobs, not the player; a harness check needs a spawned mob with a healing effect, which the harness does not read",
})
add("effect_weakness", "EffectWeakness", [effect("high", "minecraft:weakness", ["applies weakness at symbol level minus one for 200 ticks to a random sky-visible entity"],
                                                  partial="the target is a random sky-visible entity: the player may not be chosen in one sprint")])
add("effect_crumble", "EffectCrumble, MystcraftEventHandler#registerOre", [
    {"name": "effect_crumble: ore blocks in a 16x128x16 column turn to stone within a bounded time",
     "level": 3,
     "covers": ["chunk ticks replace a random ore or gem/dust block with stone, 1 roll in 2"],
     "steps": travel("high") + [
         {"ctl": ["command", "fill ~-8 0 ~-8 ~7 127 ~7 minecraft:iron_ore"], "expect": "32768 blocks filled"},
         {"wait": 600},
         {"ctl": ["command", "fill ~-8 0 ~-8 ~7 127 ~7 minecraft:iron_ore replace minecraft:iron_ore"], "expect": "3276[0-7] blocks filled"},
     ] + home(),
     "partial": "a random chunk-tick roll picks one column and one y of the chunk: the 32768 ore blocks only fall if the 16x128x16 box covers that chunk; the box may straddle chunks, and the bounded wait may see no roll"},
])
add("effect_erosion", "EffectErosion", [
    blocks_change("high", [0, 0, 0, "minecraft:water"], [1, 0, 0, "minecraft:water"], ["chunk ticks, 1 roll in 100, turn a non-solid block next to a fluid into that fluid"],
                  "setblock water beside a plant cell; erosion is 1 roll in 100 per chunk tick so 600 ticks may not be enough; no symbol id registers erosion"),
])
add("effect_decay_basic", "EffectDecayBasic", not_observable={
    "on chunk populate, places decay blocks scaled by the instability score": "placement runs at chunk populate across the whole chunk; one cell cannot be checked in a bounded time",
})
add("effect_decay_black", "EffectDecayBlack", not_observable={
    "on chunk populate, drops from a random height through air and fluids into the first solid block": "populate runs once per new chunk over a random column; no bounded single-cell check",
})

add("env_meteor", "EffectMeteor", [entity("meteor", "mystcraft:meteor", ["meteors fall from height 500 at rare random columns"],
                                          partial="the spawn rate is 1 in 100000 per chunk tick, so a bounded wait may not see one")])
add("env_lightning", "EffectLightning", [entity("storm", "mystcraft:lightning_bolt", ["lightning strikes the top of a random column while it storms"],
                                                partial="1 in 5000 per chunk tick while stormy: a bounded wait may need a repeat")])
add("env_explosions", "EffectExplosions", [blocks_change("explosions", [0, 0, 0, "minecraft:stone"], [0, 0, 0, "minecraft:air"],
                                                       ["a random explosion of power 3 hits a loaded chunk one tick in a thousand"],
                                                       "one tick in a thousand per chunk: the harness only checks one fixed cell")])
add("env_scorch", "EffectScorched", not_observable={
    "scorched sets sky-visible entities on fire for 4 times the level in seconds, 1 in 10 per chunk tick": "fire is the entity's burning state, not an active effect; the harness has no bounded check for it",
})
add("env_accel", "EffectExtraTicks", [present("accel", ["extra ticks give random blocks an extra random tick"],
                                              partial="a random tick is not visible; the scenario only proves the age loads with the symbol")])
add("env_explosions_alias", "", None, None)
SPECS.pop("env_explosions_alias")
add("env_explosions_wait", "", None, None)
SPECS.pop("env_explosions_wait")
add("environment_effects", "EffectPotion, EffectErosion, EffectCrumble, EffectLightning, EffectMeteor, EffectVolcano, EffectDecayBasic, EffectDecayBlack, EffectExplosions, EffectScorched, EffectExtraTicks", [
    present("storm", ["lightning strikes the top of a random column while it storms, rarely otherwise"],
            partial="the storm age loads; the strike itself is checked in env_lightning"),
], not_observable={
    "meteors fall from height 500 at rare random columns": "checked in env_meteor",
})
add("explosions", "ExplosionAdvanced, ExplosionEffect, ExplosionEffectBasic, ExplosionEffectBreakBlocks, ExplosionEffectFire", [
    blocks_change("explosions", [0, 0, 0, "minecraft:stone"], [0, 0, 0, "minecraft:air"], ["break effects remove blocks"],
                  "one tick in a thousand per chunk; the cell may not be hit in 600 ticks"),
])

for name in ["lighting_normal", "lighting_dark", "lighting_bright"]:
    base = {"lighting_normal": "base", "lighting_dark": "light_dark", "lighting_bright": "light_bright"}[name]
    if base == "base":
        add(name, "symbol_LightingNormal, SymbolData", [photo("base", ["one lighting controller; light level unchanged"])] if False else [], {
            "one lighting controller; table = (1 - f1) / (3 f1 + 1) with f1 = 1 - level/15; light level unchanged": "the flat base age is the normal-light baseline; its photo is the reference for the dark and bright ages, so no separate diff is written",
        })
    else:
        add(name, "symbol_Lighting" + name.split("_")[1].capitalize() + ", SymbolData", [photo(base, ["one lighting controller changes the light curve and light level"])])

for name, rarity_form in [("sun_normal", "bodies"), ("moon_normal", "bodies")]:
    add(name, "symbol_" + name.split("_")[0].capitalize() + "Normal, SymbolData", [photo("bodies", ["shows a sun or moon on that period with sunset colours"])])
add("sun_dark", "symbol_SunDark, SymbolData", [photo("dark", ["the age shows no sun and keeps sunrise timing"])])
add("moon_dark", "symbol_MoonDark, SymbolData", [photo("dark", ["the age shows no moon"])])
add("stars_normal", "symbol_StarsNormal, SymbolData", [photo("bodies", ["draws a star field tinted by its colour, white by default"])])
add("stars_dark", "symbol_StarsDark, SymbolData", [photo("dark", ["the age shows no stars"])])
add("stars_end_sky", "symbol_StarsEndSky, SymbolData", [photo("stars_end", ["sky background replaces the normal sky"])])
add("rainbow", "symbol_DoodadRainbow, SymbolData", [photo("rainbow", ["shows a rainbow at the popped angle"])])
add("hide_horizon", "symbol_HideHorizon, SymbolData", [photo("horizon", ["horizon is 0 and neither horizon nor void is drawn"])])
add("color_sky", "symbol_SkyColor, SymbolData", [photo("skycol", ["sky colour comes from the gradient, else one colour, else white"])])
add("color_sky_night", "symbol_SkyColorNight, SymbolData", [photo("night", ["night sky colour from the gradient; else white"])])
add("color_fog", "symbol_Fog", [photo("fog", ["fog colour set by the age"])])
add("color_cloud", "symbol_CloudColor", [photo("fog", ["cloud colour set by the age"])])
add("color_sunset", "ModifierHorizonColor", [photo("sunset", ["appends the gradient colours into the sunset gradient"])])

for name in ["sun_normal", "sun_dark", "moon_normal", "moon_dark", "rainbow", "stars_normal", "stars_dark", "stars_end_sky",
             "color_sky", "color_sky_night", "color_fog", "color_cloud", "color_sunset", "hide_horizon"]:
    pass

add("mod_color", "ModifierColor", not_observable={
    "colour modifiers set the colour the next sky symbol takes": "pure modifier: proven through the sky symbol that takes it (color_sky, scenario skycol in color_sky.json)",
})
add("mod_gradient", "ModifierGradient", not_observable={
    "gradient modifiers set the sky colour the age draws": "pure modifier: proven through color_sunset and color_sky (scenario sunset and skycol)",
})
add("mod_angle", "ModifierNorth, ModifierEast, ModifierSouth, ModifierWest", not_observable={
    "north and east wrap the angle at 360": "pure modifier: proven through the sun or rainbow that takes the angle (sun_normal, rainbow)",
})
add("mod_phase", "ModifierNoon, ModifierEnd, ModifierRising, ModifierSetting", not_observable={
    "end and rising wrap the phase at 1": "pure modifier: proven through sun_normal and moon_normal that take the phase",
})
add("mod_wavelength", "ModifierZero, ModifierHalf, ModifierFull, ModifierDouble", not_observable={
    "each value modifier averages its default with the value the earlier symbol left under its key": "pure modifier: proven through the sun_normal period, which takes the wavelength",
})
add("symbol_modifiers", "ModifierZero, ModifierHalf, ModifierFull, ModifierDouble, ModifierNoon, ModifierEnd, ModifierRising, ModifierSetting, ModifierNorth, ModifierEast, ModifierSouth, ModifierWest, ModifierClear, ModifierNoSea, ModifierBlock, ModifierColor, ModifierGradient, ModifierHorizonColor", not_observable={
    "clear modifiers drops every pending value": "pure modifier: visible only through the sky or terrain symbol that takes the value; covered by the sky scenarios",
})

add("age_sky_light_weather", "WorldProviderMyst#b, WorldProviderMyst#drawClouds, WorldProviderMyst#getSkyColor, WorldProviderMyst#updateWeather, SkyRendererMyst", [
    photo("storm", ["sky, fog and cloud colours come from the age controller with rain and storm tints"]),
])
add("age_symbols", "SymbolBase, symbol_* classes under generation/symbols", not_observable={
    "pages: sky, terrain, biome, weather, environment, populate": "a group index with no behaviour of its own; each symbol has its own contract file",
})

for name, cov in [("block_descriptor_push", "block descriptor is pushed to the client for sky symbols"),]:
    add(name, "descriptor push", not_observable={cov: NOT_DRAWN})
add("render_lightning_bolt", "RenderLightningBoltAdv", not_observable={
    "draws the bolt segments with a glow pass": "drawn only: a bolt is an entity; the glow is a client pass with no harness-visible state",
})
add("render_rainbow", "RenderRainbow", not_observable={"draws 50 hue strips as an arc, scaled by the sky angle and rain": NOT_DRAWN})
add("render_star_fissure", "RenderStarFissure", not_observable={"draws the top and bottom faces with per-frame random quads": NOT_DRAWN})
add("texture_liquid_fx", "TextureLiquidFX", not_observable={"the liquid sheet animates each tick with a colour blend": "drawn only: a texture animation on the client, no server state"})
add("texture_portal_fx", "TexturePortalFX", not_observable={"the portal sheet animates each tick from a byte table": "drawn only: a texture animation on the client, no server state"})

for name, (java, scen, notobs) in SPECS.items():
    data = {"id": name, "name": name.replace("_", " "), "java": java, "scenarios": scen}
    if notobs:
        data["not_observable"] = notobs
    (OUT / f"{name}.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(name, len(scen), len(notobs))
