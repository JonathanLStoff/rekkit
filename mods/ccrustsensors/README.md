# ccRustSensors (`ccrustsensors`)

Sensors that let a computer read the blocks and creatures around them, for Minecraft 26.4.1 on Horizon. It needs
`computercraft`. The behaviour outline is `planning/mods/ccrustsensors.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`), and the Lua programs in `hooks/lua/`
- `content/`: data and assets

## What it adds

- **Sensor**: reads what is around it. It holds one module card and one transmitter card, and has a name.
- **Sensor Controller**: a peripheral of type `SensorController` through which a computer reads the sensors on its
  channel.
- **Blank Transmitter Card** and ten **Transmitter Card**s, one colour for each channel from 1 to 10.
- **Blank Sensor Card** and the module cards, one kind for each sensor:
  - **World SensorModule**: animals, mobs and players loaded, light, weather, time of day and biome.
  - **Inventory SensorModule**: the slots and items of containers.
  - **Proximity SensorModule**: living things and players nearby.
  - **Buildcraft SensorModule** (needs `buildrust`): engines, quarry, mining well, refinery, tanks, filler, builder and
    pump.
  - **IndustrialCraft2 SensorModule** (needs `inrustrialcraft_2`): reactor and its parts, EU storage.
  - **RedPower2 SensorModule** (needs `rustpower_2`): battery box, furnaces, disk drive, monitor, processor, IO
    expander and frame motor.
  - **EquivalentExchange SensorModule** (needs `equivalent_rust_2`): collectors, furnaces, relays and condenser.
  - **Forestry**, **APS** and **TC2 SensorModule**: can be made, but a sensor does not take them.
  - **Magic SensorModule**: a debugging tool, off by default, with no recipe.
- Seven **Computer Chip**s used in crafting.

## Using the sensors

1. Place a Sensor Controller against a side of a computer. Place a Sensor near what you want to read.
2. Right-click the controller with an empty hand and press **New** to take a channel.
3. Put a Blank Transmitter Card in the controller's slot, press **Encode** and take the card out. Right-clicking the
   controller with blank cards in hand turns the whole stack into cards of its channel.
4. Right-click the Sensor with the encoded card. Then open the Sensor with an empty hand and put the module card in the
   other slot. Of the module cards, only the Proximity one can be put in by clicking the Sensor.
5. Give each Sensor its own name in its screen. It is called "Sensor" until you do.
6. On the computer run `ccSensors/console`. Choose a sensor, a probe and a target, then `getReading`. `help ccSensors`
   lists the other programs.

In your own programs use the `sensors` API. `sensors.getController()` gives the controller's side,
`sensors.getSensors(side)` the sensor names, `sensors.getProbes(side, sensor)` its probes, and
`sensors.getReading2(side, sensor, probe, target)` a reading.

A sensor reads blocks up to 2 away, or 10 with the IndustrialCraft2 module; the Proximity module reaches 10. A program
can change the range, from 1 to 10, with `sensors.setSensorRange`.

The `;` key opens SensorNet, a list of the channels with their controllers and sensors.

## Settings

In the `[general]` table of the mod's config file:

- `max_channels` (10): how many channels the controllers may give out, up to 10.
- `max_sensor_range` (10): how far a sensor looks at most, in blocks, from 1 to 10.

## Differences from the original

- A sensor or controller removed without being broken by a player (`/fill`, an explosion) frees its channel at the next
  tick.
- Of two sensors with the same name, the one that joined the channel first is read. In the original it was chance.
- Pipes and other automation can only put the right kind of card in each slot. The original crashed on anything else.
- A screen closes when its block is gone or you are 8 blocks away. The original let it stay open.
- `setSensorRange` takes a number as well as a text.
- A program that finds no controller, target or sensor says so and ends. The originals crashed or looped.
- `dash_multiEngine` keeps refreshing. The original failed at its first refresh.

## Licence

The upstream mod is by yoskaz01, names no licence and is treated as All Rights Reserved: this is an independent
implementation of its gameplay behaviour under the MIT licence, with no upstream code and with all art drawn new.
