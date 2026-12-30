"""Writes planning/mods/blood_magic.contract/<ritual id>.json for the ritual_fx_one ids.

Layouts, costs and tiers come from the Java (BloodMagic AW001-AW018, see the ticket's spec
sections); the L2 and L3 attribute texts are read from planning/mods/blood_magic.features.json.
Run from the repo root: python mods/blood_magic/gen_contracts_ritual_fx_one.py
"""
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "blood_magic.contract"
FEATURES = ROOT / "planning" / "mods" / "blood_magic.features.json"

RUNES = {0: "blank", 1: "water", 2: "fire", 3: "earth", 4: "air", 5: "dusk", 6: "dawn"}
MASTER = "blood_magic:master_ritual_stone"
MASTER_ID = "master_ritual_stone"
CRYSTAL = {1: "blood_magic:activation_crystal", 2: "blood_magic:awakened_activation_crystal"}

# id: tier, activation LP, refresh LP, layout [x, y, z, rune type], extra setup, extra steps, expect steps
RITUALS = {
    "ritual_water": dict(tier=1, act=500, refresh=25, layout=[[-1, 0, 1, 1], [-1, 0, -1, 1], [1, 0, -1, 1], [1, 0, 1, 1]],
                         pre=[], post=[], expect=[{"expect_block": [0, 1, 0, "minecraft:water"]}]),
    "ritual_lava": dict(tier=1, act=10000, refresh=500, layout=[[1, 0, 0, 2], [-1, 0, 0, 2], [0, 0, 1, 2], [0, 0, -1, 2]],
                        pre=[], post=[], expect=[{"expect_block": [0, 1, 0, "minecraft:lava"]}]),
    "ritual_green_grove": dict(tier=1, act=1000, refresh=20,
                               layout=[[1, 0, 0, 1], [-1, 0, 0, 1], [0, 0, 1, 1], [0, 0, -1, 1], [-1, 0, 1, 3], [1, 0, 1, 3], [-1, 0, -1, 3], [1, 0, -1, 3]],
                               pre=[{"setblock": [0, 1, 0, "minecraft:farmland"]}, {"setblock": [0, 2, 0, "minecraft:wheat[age=0]"]}],
                               post=[{"wait": 400}], expect=[{"expect_block": [0, 2, 0, "age=[1-9]"]}]),
    "ritual_magnetism": dict(tier=1, act=5000, refresh=50,
                             layout=[[1, 0, 1, 3], [1, 0, -1, 3], [-1, 0, 1, 3], [-1, 0, -1, 3], [2, 1, 0, 3], [0, 1, 2, 3], [-2, 1, 0, 3], [0, 1, -2, 3],
                                     [2, 1, 2, 4], [2, 1, -2, 4], [-2, 1, 2, 4], [-2, 1, -2, 4], [2, 2, 0, 2], [0, 2, 2, 2], [-2, 2, 0, 2], [0, 2, -2, 2]],
                             pre=[{"setblock": [2, -1, 0, "minecraft:iron_ore"]}], post=[{"wait": 150}],
                             expect=[{"expect_block": [2, -1, 0, "minecraft:air"]},
                                     {"expect_blocks": [-2, 1, -2, 2, 3, 2, "minecraft:iron_ore", ">=1"]}]),
    "ritual_regen": dict(tier=1, act=25000, refresh=20,
                         layout=[[4, 0, 0, 4], [5, 0, -1, 4], [5, 0, 1, 4], [-4, 0, 0, 4], [-5, 0, -1, 4], [-5, 0, 1, 4], [0, 0, 4, 2], [-1, 0, 5, 2], [1, 0, 5, 2],
                                 [0, 0, -4, 2], [-1, 0, -5, 2], [1, 0, -5, 2], [3, 0, 5, 1], [5, 0, 3, 1], [3, 0, -5, 1], [5, 0, -3, 1], [-3, 0, 5, 1],
                                 [-5, 0, 3, 1], [-3, 0, -5, 1], [-5, 0, -3, 1], [-3, 0, -3, 5], [-3, 0, 3, 5], [3, 0, -3, 5], [3, 0, 3, 5],
                                 [4, 0, 5, 3], [4, -1, 5, 3], [5, 0, 4, 3], [5, -1, 4, 3], [5, 0, 5, 3], [4, 0, -5, 3], [4, -1, -5, 3], [5, 0, -4, 3],
                                 [5, -1, -4, 3], [5, 0, -5, 3], [-4, 0, 5, 3], [-4, -1, 5, 3], [-5, 0, 4, 3], [-5, -1, 4, 3], [-5, 0, 5, 3],
                                 [-4, 0, -5, 3], [-4, -1, -5, 3], [-5, 0, -4, 3], [-5, -1, -4, 3], [-5, 0, -5, 3]],
                         pre=[], post=[{"tp": [0, 1, 0]}, {"command": "effect give @s minecraft:instant_damage 1 1"}, {"wait": 120}],
                         expect=[{"expect_effect": "regeneration"}]),
    "ritual_containment": dict(tier=1, act=2000, refresh=1,
                               layout=[[1, 0, 0, 3], [-1, 0, 0, 3], [0, 0, 1, 3], [0, 0, -1, 3], [2, 0, 2, 3], [2, 0, -2, 3], [-2, 0, 2, 3],
                                       [-2, 0, -2, 3], [1, 5, 0, 3], [-1, 5, 0, 3], [0, 5, 1, 3], [0, 5, -1, 3], [2, 5, 2, 3], [2, 5, -2, 3],
                                       [-2, 5, 2, 3], [-2, 5, -2, 3]],
                               pre=[], post=[{"tp": [0, 1, 0]}, {"command": "execute at @s run summon minecraft:cow ~4 ~ ~"}, {"wait": 200}],
                               expect=[{"expect_entity": ["minecraft:cow", ">=1"], "radius": 3.7}]),
    "ritual_interdiction": dict(tier=1, act=1000, refresh=1,
                                layout=[[1, 0, 0, 4], [-1, 0, 0, 4], [0, 0, 1, 4], [0, 0, -1, 4], [-1, 0, 1, 4], [1, 0, 1, 4], [-1, 0, -1, 4], [1, 0, -1, 4]],
                                pre=[], post=[{"tp": [0, 1, 0]}, {"command": "execute at @s run summon minecraft:cow ~1 ~ ~"}, {"wait": 100}],
                                expect=[{"expect_entity": ["minecraft:cow", "==0"], "radius": 2}]),
    "ritual_binding": dict(tier=1, act=5000, refresh=0,
                           layout=[[3, 0, 0, 2], [-3, 0, 0, 2], [0, 0, 3, 2], [0, 0, -3, 2], [2, 0, 2, 4], [-2, 0, 2, 4], [2, 0, -2, 4], [-2, 0, -2, 4],
                                   [4, 2, 0, 1], [-4, 2, 0, 1], [0, 2, 4, 1], [0, 2, -4, 1], [3, 2, 3, 3], [3, 2, -3, 3], [-3, 2, 3, 3], [-3, 2, -3, 3],
                                   [4, 1, 0, 0], [-4, 1, 0, 0], [0, 1, 4, 0], [0, 1, -4, 0], [3, 1, 3, 0], [3, 1, -3, 0], [-3, 1, 3, 0], [-3, 1, -3, 0]],
                           pre=[], post=[], expect=None),
    "ritual_unbinding": dict(tier=1, act=30000, refresh=0,
                             layout=[[-2, 0, 0, 4], [2, 0, 0, 4], [0, 0, 2, 4], [0, 0, -2, 4], [-2, 0, -2, 3], [-2, 0, -3, 3], [-3, 0, -2, 3], [2, 0, -2, 3],
                                     [2, 0, -3, 3], [3, 0, -2, 3], [-2, 0, 2, 3], [-2, 0, 3, 3], [-3, 0, 2, 3], [2, 0, 2, 3], [2, 0, 3, 3], [3, 0, 2, 3],
                                     [3, 1, 3, 0], [3, 1, -3, 0], [-3, 1, -3, 0], [-3, 1, 3, 0], [3, 2, 3, 0], [3, 2, -3, 0], [-3, 2, -3, 0], [-3, 2, 3, 0],
                                     [3, 3, 3, 2], [3, 3, -3, 2], [-3, 3, -3, 2], [-3, 3, 3, 2], [-5, 0, 0, 2], [5, 0, 0, 2], [0, 0, 5, 2], [0, 0, -5, 2]],
                             pre=[], post=[], expect=None),
    "ritual_high_jump": dict(tier=1, act=1000, refresh=5,
                             layout=[[1, -1, 1, 4], [-1, -1, 1, 4], [-1, -1, -1, 4], [1, -1, -1, 4], [1, 0, 1, 4], [-1, 0, 1, 4], [-1, 0, -1, 4],
                                     [1, 0, -1, 4], [1, 1, 1, 4], [-1, 1, 1, 4], [-1, 1, -1, 4], [1, 1, -1, 4]],
                             pre=[], post=[{"tp": [0, 1, 0]}, {"command": "execute at @s run summon minecraft:cow ~ ~ ~"}, {"wait": 20}],
                             expect=[{"expect_entity": ["minecraft:cow", "==0"], "radius": 1}]),
    "ritual_crusher": dict(tier=1, act=2500, refresh=7,
                           layout=[[0, 0, 1, 3], [1, 0, 0, 3], [0, 0, -1, 3], [-1, 0, 0, 3], [2, 0, 0, 2], [0, 0, 2, 2], [-2, 0, 0, 2], [0, 0, -2, 2],
                                   [2, 0, 2, 5], [2, 0, -2, 5], [-2, 0, 2, 5], [-2, 0, -2, 5], [2, 1, 0, 4], [-2, 1, 0, 4], [0, 1, 2, 4], [0, 1, -2, 4]],
                           pre=[{"build": [[dx, -2 + dy, dz, "minecraft:stone"] for dx in (-1, 0, 1) for dy in (-1, 0, 1) for dz in (-1, 0, 1)]},
                                {"setblock": [0, 1, 0, "minecraft:chest"]}],
                           post=[{"wait": 200}],
                           expect=[{"expect_blocks": [-1, -3, -1, 1, -1, 1, "minecraft:stone", "<=8"]}]),
    "ritual_speed": dict(tier=1, act=1000, refresh=5,
                         layout=[[0, 0, -2, 5], [1, 0, -1, 4], [-1, 0, -1, 4], [2, 0, 0, 4], [-2, 0, 0, 4], [2, 0, 1, 4], [-2, 0, 1, 4], [2, 0, 2, 4], [-2, 0, 2, 4]],
                         pre=[], post=[{"tp": [0, 1, 0]}, {"command": "execute at @s run summon minecraft:cow ~1 ~ ~"}, {"wait": 60}],
                         expect=[{"expect_entity": ["minecraft:cow", "==0"], "radius": 2}]),
    "ritual_animal_growth": dict(tier=1, act=10000, refresh=2,
                                 layout=[[0, 0, 2, 5], [2, 0, 0, 5], [0, 0, -2, 5], [-2, 0, 0, 5], [0, 0, 1, 1], [1, 0, 0, 1], [0, 0, -1, 1], [-1, 0, 0, 1],
                                         [1, 0, 2, 3], [-1, 0, 2, 3], [1, 0, -2, 3], [-1, 0, -2, 3], [2, 0, 1, 4], [2, 0, -1, 4], [-2, 0, 1, 4], [-2, 0, -1, 4]],
                                 pre=[], post=[], expect=None),
    "ritual_suffering": dict(tier=1, act=50000, refresh=2,
                             layout=[[1, 0, 1, 2], [-1, 0, 1, 2], [1, 0, -1, 2], [-1, 0, -1, 2], [2, -1, 2, 2], [2, -1, -2, 2], [-2, -1, 2, 2], [-2, -1, -2, 2],
                                     [0, -1, 2, 3], [2, -1, 0, 3], [0, -1, -2, 3], [-2, -1, 0, 3], [-3, -1, -3, 5], [3, -1, -3, 5], [-3, -1, 3, 5], [3, -1, 3, 5],
                                     [2, -1, 4, 1], [4, -1, 2, 1], [-2, -1, 4, 1], [4, -1, -2, 1], [2, -1, -4, 1], [-4, -1, 2, 1], [-2, -1, -4, 1], [-4, -1, -2, 1],
                                     [1, 0, 4, 1], [4, 0, 1, 1], [1, 0, -4, 1], [-4, 0, 1, 1], [-1, 0, 4, 1], [4, 0, -1, 1], [-1, 0, -4, 1], [-4, 0, -1, 1],
                                     [4, 1, 0, 4], [0, 1, 4, 4], [-4, 1, 0, 4], [0, 1, -4, 4]],
                             pre=[], post=[], expect=None),
    "ritual_feathered_knife": dict(tier=1, act=50000, refresh=20,
                                   layout=[[1, 0, 0, 5], [-1, 0, 0, 5], [0, 0, 1, 5], [0, 0, -1, 5], [2, -1, 0, 1], [-2, -1, 0, 1], [0, -1, 2, 1], [0, -1, -2, 1],
                                           [1, -1, 1, 4], [1, -1, -1, 4], [-1, -1, 1, 4], [-1, -1, -1, 4], [4, -1, 2, 2], [2, -1, 4, 2], [-4, -1, 2, 2], [2, -1, -4, 2],
                                           [4, -1, -2, 2], [-2, -1, 4, 2], [-4, -1, -2, 2], [-2, -1, -4, 2], [4, 0, 2, 3], [2, 0, 4, 3], [-4, 0, 2, 3], [2, 0, -4, 3],
                                           [4, 0, -2, 3], [-2, 0, 4, 3], [-4, 0, -2, 3], [-2, 0, -4, 3], [4, 0, 3, 3], [3, 0, 4, 3], [-4, 0, 3, 3], [3, 0, -4, 3],
                                           [4, 0, -3, 3], [-3, 0, 4, 3], [-4, 0, -3, 3], [-3, 0, -4, 3], [3, 0, 3, 4], [3, 0, -3, 4], [-3, 0, 3, 4], [-3, 0, -3, 4]],
                                   pre=[], post=[], expect=None),
    "ritual_feathered_earth": dict(tier=2, act=100000, refresh=0,
                                   layout=[[1, 0, 0, 5], [-1, 0, 0, 5], [0, 0, 1, 5], [0, 0, -1, 5], [2, 0, 2, 4], [-2, 0, 2, 4], [-2, 0, -2, 4], [2, 0, -2, 4],
                                           [1, 0, 3, 3], [0, 0, 3, 3], [-1, 0, 3, 3], [1, 0, -3, 3], [0, 0, -3, 3], [-1, 0, -3, 3], [3, 0, 1, 3], [3, 0, 0, 3],
                                           [3, 0, -1, 3], [-3, 0, 1, 3], [-3, 0, 0, 3], [-3, 0, -1, 3], [4, 4, 4, 2], [-4, 4, 4, 2], [-4, 4, -4, 2], [4, 4, -4, 2],
                                           [4, 5, 5, 4], [4, 5, 3, 4], [5, 5, 4, 4], [3, 5, 4, 4], [-4, 5, 5, 4], [-4, 5, 3, 4], [-5, 5, 4, 4], [-3, 5, 4, 4],
                                           [4, 5, -5, 4], [4, 5, -3, 4], [5, 5, -4, 4], [3, 5, -4, 4], [-4, 5, -5, 4], [-4, 5, -3, 4], [-5, 5, -4, 4], [-3, 5, -4, 4]],
                                   pre=[], post=[], expect=None),
    "ritual_gaia": dict(tier=2, act=1000000, refresh=0,
                        layout=[[1, 0, -2, 4], [1, 0, -3, 4], [2, 0, -1, 4], [3, 0, -1, 4], [1, 0, 2, 4], [1, 0, 3, 4], [2, 0, 1, 4], [3, 0, 1, 4],
                                [-1, 0, -2, 4], [-1, 0, -3, 4], [-2, 0, -1, 4], [-3, 0, -1, 4], [-1, 0, 2, 4], [-1, 0, 3, 4], [-2, 0, 1, 4], [-3, 0, 1, 4],
                                [3, 0, -3, 3], [3, 0, -4, 3], [4, 0, -3, 3], [4, 0, -5, 2], [5, 0, -4, 2], [3, 0, 3, 3], [3, 0, 4, 3], [4, 0, 3, 3],
                                [4, 0, 5, 2], [5, 0, 4, 2], [-3, 0, 3, 3], [-3, 0, 4, 3], [-4, 0, 3, 3], [-4, 0, 5, 2], [-5, 0, 4, 2], [-3, 0, -3, 3],
                                [-3, 0, -4, 3], [-4, 0, -3, 3], [-4, 0, -5, 2], [-5, 0, -4, 2], [0, 0, -5, 1], [-1, 0, -6, 1], [1, 0, -6, 1], [-1, 0, -8, 0],
                                [0, 0, -8, 0], [1, 0, -8, 0], [-1, 0, -10, 5], [0, 0, -10, 5], [1, 0, -10, 5], [0, 0, 5, 1], [-1, 0, 6, 1], [1, 0, 6, 1],
                                [-1, 0, 8, 0], [0, 0, 8, 0], [1, 0, 8, 0], [-1, 0, 10, 5], [0, 0, 10, 5], [1, 0, 10, 5], [-5, 0, 0, 1], [-6, 0, -1, 1],
                                [-6, 0, 1, 1], [-8, 0, -1, 0], [-8, 0, 0, 0], [-8, 0, 1, 0], [-10, 0, -1, 5], [-10, 0, 0, 5], [-10, 0, 1, 5], [5, 0, 0, 1],
                                [6, 0, -1, 1], [6, 0, 1, 1], [8, 0, -1, 0], [8, 0, 0, 0], [8, 0, 1, 0], [10, 0, -1, 5], [10, 0, 0, 5], [10, 0, 1, 5],
                                [6, 0, -6, 4], [6, 0, -7, 4], [7, 0, -6, 4], [7, 0, -5, 3], [5, 0, -7, 3], [8, 0, -5, 5], [8, 0, -4, 3], [9, 0, -4, 3],
                                [5, 0, -8, 5], [4, 0, -8, 3], [4, 0, -9, 3], [-6, 0, 6, 4], [-6, 0, 7, 4], [-7, 0, 6, 4], [-7, 0, 5, 3], [-5, 0, 7, 3],
                                [-8, 0, 5, 5], [-8, 0, 4, 3], [-9, 0, 4, 3], [-5, 0, 8, 5], [-4, 0, 8, 3], [-4, 0, 9, 3], [6, 0, 6, 2], [6, 0, 7, 2],
                                [7, 0, 6, 2], [7, 0, 5, 1], [5, 0, 7, 1], [8, 0, 5, 5], [8, 0, 4, 1], [9, 0, 4, 1], [5, 0, 8, 5], [4, 0, 8, 1], [4, 0, 9, 1],
                                [-6, 0, -6, 2], [-6, 0, -7, 2], [-7, 0, -6, 2], [-7, 0, -5, 1], [-5, 0, -7, 1], [-8, 0, -5, 5], [-8, 0, -4, 1], [-9, 0, -4, 1],
                                [-5, 0, -8, 5], [-4, 0, -8, 1], [-4, 0, -9, 1]],
                        pre=[], post=[], expect=None),
    "ritual_condor": dict(tier=2, act=1000000, refresh=0,
                          layout=[[1, 0, 0, 5], [-1, 0, 0, 5], [0, 0, 1, 5], [0, 0, -1, 5], [2, 0, 2, 4], [-2, 0, 2, 4], [-2, 0, -2, 4], [2, 0, -2, 4],
                                  [1, 0, 3, 3], [0, 0, 3, 3], [-1, 0, 3, 3], [1, 0, -3, 3], [0, 0, -3, 3], [-1, 0, -3, 3], [3, 0, 1, 3], [3, 0, 0, 3],
                                  [3, 0, -1, 3], [-3, 0, 1, 3], [-3, 0, 0, 3], [-3, 0, -1, 3], [-3, 0, -4, 1], [-4, 0, -3, 1], [-3, 0, 4, 1], [4, 0, -3, 1],
                                  [3, 0, -4, 1], [-4, 0, 3, 1], [3, 0, 4, 1], [4, 0, 3, 1], [-1, 1, 0, 2], [1, 1, 0, 2], [0, 1, -1, 2], [0, 1, 1, 2],
                                  [-2, 1, 0, 0], [2, 1, 0, 0], [0, 1, -2, 0], [0, 1, 2, 0], [-4, 1, 0, 0], [4, 1, 0, 0], [0, 1, -4, 0], [0, 1, 4, 0],
                                  [-5, 1, 0, 4], [5, 1, 0, 4], [0, 1, -5, 4], [0, 1, 5, 4], [5, 0, 0, 5], [-5, 0, 0, 5], [0, 0, 5, 5], [0, 0, -5, 5],
                                  [-2, 2, 0, 3], [2, 2, 0, 3], [0, 2, -2, 3], [0, 2, 2, 3], [-3, 2, 0, 3], [3, 2, 0, 3], [0, 2, -3, 3], [0, 2, 3, 3],
                                  [-4, 2, 0, 3], [4, 2, 0, 3], [0, 2, -4, 3], [0, 2, 4, 3], [2, 4, 1, 2], [1, 4, 2, 2], [-2, 4, 1, 2], [1, 4, -2, 2],
                                  [2, 4, -1, 2], [-1, 4, 2, 2], [-2, 4, -1, 2], [-1, 4, -2, 2], [2, 4, 2, 4], [-2, 4, 2, 4], [2, 4, -2, 4], [-2, 4, -2, 4],
                                  [-4, 2, -4, 2], [4, 2, 4, 2], [4, 2, -4, 2], [-4, 2, 4, 2], [3, 4, -1, 3], [-3, 4, -1, 3], [-1, 4, 3, 3], [-1, 4, -3, 3],
                                  [3, 4, 0, 3], [-3, 4, 0, 3], [0, 4, 3, 3], [0, 4, -3, 3], [3, 4, 1, 3], [-3, 4, 1, 3], [1, 4, 3, 3], [1, 4, -3, 3]],
                          pre=[], post=[{"tp": [0, 1, 0]}, {"wait": 40}],
                          expect=[{"expect_effect": "(?i)flight"}]),
}


def block(t):
    return "blood_magic:ritual_stone[rune=%s]" % RUNES[t]


def attributes(fid):
    """Return the feature's attribute texts (L2 start, L3 effect), read from the outline."""
    def walk(node):
        if isinstance(node, dict):
            if node.get("id") == fid and isinstance(node.get("attributes"), list):
                return node["attributes"]
            for v in node.values():
                found = walk(v)
                if found:
                    return found
        elif isinstance(node, list):
            for v in node:
                found = walk(v)
                if found:
                    return found
        return None
    attrs = walk(json.loads(FEATURES.read_text(encoding="utf-8")))
    if not attrs or len(attrs) < 2:
        raise SystemExit("feature %s: attributes not found in %s" % (fid, FEATURES.name))
    # covers repeat the attribute as the contract check names it: "<feature id>: <text without its Lnn: level>"
    canon = [fid + ": " + re.sub(r"^L\d+: ", "", a) for a in attrs[:2]]
    return canon[0], canon[1]


def prelude(fid, spec, lp):
    steps = [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, MASTER]}]
    steps += [{"setblock": [x, y, z, block(t)]} for x, y, z, t in spec["layout"]]
    steps += [{"give": CRYSTAL[spec["tier"]]}, {"hold": CRYSTAL[spec["tier"]]},
              {"command": "bloodmagic bind"}, {"command": "bloodmagic network set @s %d" % lp}, {"wait": 20},
              {"command": "bloodmagic network get @s", "save": {"name": "before", "regex": "(\\d+)LP"}}]
    return steps


def activate(spec, fid):
    return [{"use": CRYSTAL[spec["tier"]], "on": [0, 0, 0]}, {"wait": 40},
            {"expect_data": [0, 0, 0, "\"Active\":true"]},
            {"command": "bloodmagic network get @s", "save": {"name": "after", "regex": "(\\d+)LP"}}]


def build(fid, spec):
    l2, l3 = attributes(fid)
    lp_start = spec["act"] + 100
    start_steps = prelude(fid, spec, lp_start) + activate(spec, fid) + [
        {"expect_value": "$before - $after >= %d" % spec["act"]},
        {"expect_value": "$before - $after < %d" % (spec["act"] + 4 * spec["refresh"] + 1)}]
    effect_lp = spec["act"] + 2000
    scenarios = [{"name": "%s starts from its layout for %d LP with a level %d crystal" % (fid, spec["act"], spec["tier"]),
                  "level": 2, "covers": [l2], "for": [MASTER_ID], "steps": start_steps}]
    if spec["expect"] is not None:  # no L3 scenario while the effect's check is not written (reported as untested)
        # the LP taken must cover the activation and one refresh, so a ritual that does nothing fails
        effect_steps = (prelude(fid, spec, effect_lp) + spec["pre"] + activate(spec, fid)[:2] + spec["post"] + spec["expect"]
                        + [{"command": "bloodmagic network get @s", "save": {"name": "after", "regex": "(\\d+)LP"}},
                           {"expect_value": "$before - $after >= %d" % (spec["act"] + spec["refresh"])}])
        scenarios.append({"name": "%s does its effect" % fid, "level": 3, "covers": [l3], "for": [MASTER_ID],
                          "steps": effect_steps})
    return {"id": fid, "for": [MASTER_ID], "scenarios": scenarios}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for fid, spec in RITUALS.items():
        data = build(fid, spec)
        (OUT / (fid + ".json")).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        print("wrote", fid)


if __name__ == "__main__":
    main()
