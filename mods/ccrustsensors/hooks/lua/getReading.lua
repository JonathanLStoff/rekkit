-- getReading sensor [probe]: prints the reading of every target of a sensor.
local sensor, only = ...
if not sensor then
    print("Syntax: getReading sensor [probe]")
    return
end
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
local listed = false
for _, probe in ipairs(only and { only } or sensors.getProbes(side, sensor)) do
    if only or probe ~= "TargetInfo" then
        local targets = {}
        -- A failure is one line of text; only a target has commas.
        for _, target in ipairs(sensors.getAvailableTargetsforProbe(side, sensor, probe)) do
            if string.find(target, ",", 1, true) then
                table.insert(targets, target)
            end
        end
        if #targets > 0 then
            listed = true
            sensorsUI.printPaged("[Sensor:" .. sensor .. "] [probe:" .. probe .. "]")
            for _, target in ipairs(targets) do
                sensorsUI.printPaged("  [Target:" .. target .. "]")
                local reading = sensors.getSensorReadingAsTable(side, sensor, target, probe)
                for key, value in sensors.rIterator(reading) do
                    sensorsUI.printPaged("    " .. tostring(key) .. (value == nil and "" or ":" .. tostring(value)))
                end
            end
        end
    end
end
if not listed then
    print("No targets found.")
end
