-- getProbes [sensor]: lists the probes of one sensor, or of every sensor.
local sensor = ...
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
local names = sensor and { sensor } or sensors.getSensors(side)
for _, name in ipairs(names) do
    print("Sensor:" .. name)
    local probes = sensors.getProbes(side, name)
    for _, probe in ipairs(probes) do
        print(" " .. probe)
    end
    if #probes == 0 then
        print("Can't get probe data")
    end
end
if #names == 0 then
    print("No sensors found.")
end
