-- test4: reads the first steam engine seen by the sensor named Sensor.

local SENSOR = "Sensor"
local PROBE = "SteamEngine"

local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
-- A failure is one line of text; only a target has commas.
local target = sensors.getAvailableTargetsforProbe(side, SENSOR, PROBE)[1]
if not target or not string.find(target, ",", 1, true) then
    print("No " .. PROBE .. " found by sensor " .. SENSOR .. ".")
    return
end

local data = sensors.getSensorReadingAsDict(side, SENSOR, target, PROBE)
local energy = tonumber(data["engine.energy"])
local maxEnergy = tonumber(data["engine.maxEnergy"])
local burn = tonumber(data["engine.burnTime"])
local total = tonumber(data["engine.totalBurnTime"])
if not (energy and maxEnergy and burn and total) then
    print("Can't read " .. target .. ".")
    return
end

print(target)
print(string.format("Energy: %.0f/%.0f", energy, maxEnergy))
print(string.format("Burn time: %.0f/%.0f", burn, total))
