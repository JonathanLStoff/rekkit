-- getTargets [sensor] [probe]: lists what the sensors' probes can see.
local sensor, only = ...
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
local names = sensor and { sensor } or sensors.getSensors(side)
for _, name in ipairs(names) do
    sensorsUI.printPaged("Sensor:" .. name)
    local listed = false
    for _, probe in ipairs(only and { only } or sensors.getProbes(side, name)) do
        if only or probe ~= "TargetInfo" then
            local targets = {}
            -- A failure is one line of text; only a target has commas.
            for _, target in ipairs(sensors.getAvailableTargetsforProbe(side, name, probe)) do
                if string.find(target, ",", 1, true) then
                    table.insert(targets, target)
                end
            end
            if #targets > 0 then
                listed = true
                sensorsUI.printPaged("[Probe:" .. probe .. "] [Available Targets:" .. #targets .. "]")
                for _, target in ipairs(targets) do
                    sensorsUI.printPaged("  " .. target)
                end
            end
        end
    end
    if not listed then
        print("No targets found.")
    end
end
if #names == 0 then
    print("No sensors found.")
end
