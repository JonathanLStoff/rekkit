import json

path = "planning/mods/rustpower_2.contract/assembler.json"
with open(path, "r") as f:
    data = json.load(f)

target_name = "keeps its template slots and storage inventory when its chunk reloads"
scenario = next((s for s in data["scenarios"] if s["name"] == target_name), None)

if scenario:
    scenario["steps"] = [
        {"setblock": [0, 0, 0, "rustpower_2:assembler"]},
        {"insert": [0, 0, 0, "minecraft:stone", 1]},
        {"insert": [0, 0, 0, "minecraft:dirt", 1]},
        {"reload_chunk": True},
        {"expect_container": [0, 0, 0, "minecraft:stone", ">=1"]},
        {"expect_container": [0, 0, 0, "minecraft:dirt", ">=1"]}
    ]
    with open(path, "w") as f:
        json.dump(data, f, indent=2)
    print("Done")
