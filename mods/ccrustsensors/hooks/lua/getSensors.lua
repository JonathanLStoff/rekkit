-- getSensors: lists the sensors of the controller.
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
local names = sensors.getSensors(side)
for i, name in ipairs(names) do
    sensorsUI.printPaged(i .. ":" .. name)
end
if #names == 0 then
    print("No sensors found.")
end
