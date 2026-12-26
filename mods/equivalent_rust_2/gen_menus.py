"""The menu of every device with slots (data/<mod>/horizon/menu). The slot counts are those `kit::container`
gets in hooks/src/glue; the data slots are the gauges of the screen."""

from gen_lib import DATA, write

SLOTS = {"energy_collector_mk1": 11, "energy_collector_mk2": 15, "energy_collector_mk3": 19,
         "antimatter_relay_mk1": 8, "antimatter_relay_mk2": 14, "antimatter_relay_mk3": 22,
         "dark_matter_furnace": 19, "red_matter_furnace": 27, "energy_condenser": 92, "alchemical_chest": 113,
         "dark_matter_pedestal": 1, "transmutation_tablet": 27, "alchemical_bag": 104,
         "mercurial_eye": 2}

if __name__ == "__main__":
    for name, slots in SLOTS.items():
        write(DATA / f"horizon/menu/{name}.json", {"slots": slots, "data_slots": 8})
