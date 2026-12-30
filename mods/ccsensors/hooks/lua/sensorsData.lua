-- sensorsData: what the fields of a probe's reading mean. An entry has a `label`,
-- `val` (its key in the reading) and, for a field with a limit, `maxval` (the key
-- of that limit) or `max` (a limit that is always the same). `values` lists the
-- answers a field can give.

local function field(label, val, maxval)
    return { label = label, val = val, maxval = maxval }
end

local function stage()
    local entry = field("Status", "engine.energyStage")
    entry.values = { "Blue", "Green", "Yellow", "Red" }
    return entry
end

local function limited(label, val, max)
    local entry = field(label, val)
    entry.max = max
    return entry
end

-- What all three Forestry engines have, and the fields of one of them.
local function forestryEngine(own)
    local engine = {
        energy = field("Energy", "engine.storedEnergy", "engine.maxEnergy"),
        heat = field("Heat", "engine.heat", "engine.maxHeat"),
        output = field("Output", "engine.maxEnergyExtracted"),
        progress = field("Progress", "engine.progress"),
        stage = field("Piston stage", "stagePiston"),
        speed = field("Piston speed", "pistonSpeedServer"),
    }
    for name, entry in pairs(own) do
        engine[name] = entry
    end
    return engine
end

local modules = {
    bc = {
        CombustionEngine = {
            active = field("Active", "isRedstonePowered"),
            startdelay = field("Start delay", "engine.penatlyCooling"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy"),
            heat = field("Heat", "engine.heat", "engine.MAX_HEAT"),
            fuel = field("Fuel", "engine.liquidQty", "engine.MAX_LIQUID"),
            coolant = field("Coolant", "engine.coolantQty", "engine.MAX_LIQUID"),
            burn = field("Burn Progress", "engine.burnTime", "totalBurnTime"),
        },
        SteamEngine = {
            active = field("Active", "isRedstonePowered"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy"),
            burn = field("Burn Progress", "engine.burnTime", "engine.totalBurnTime"),
        },
        RedstoneEngine = {
            active = field("Active", "isRedstonePowered"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy"),
        },
    },
    ic2 = {
        reactor = {
            heat = field("Hull Temperature", "heat", "maxheat"),
            energy = field("EU output", "output"),
            connected = field("Connected", "addedToEnergyNet"),
            size = limited("Chambers", "size", 6),
        },
        eustorage = {
            storage = field("EU Storage", "energy", "maxStorage"),
            energy = field("Redstone mode", "redstoneMode"),
            connected = field("Connected", "addedToEnergyNet"),
        },
    },
    rp2 = {
        batterybox = {
            energy = limited("Energy", "Storage", 6000),
            isPowered = field("Powered", "Powered"),
        },
        furnace = {
            burn = field("Burn Progress", "burntime", "totalburn"),
            active = field("Active", "Active"),
        },
    },
    forestry = {
        engine = forestryEngine({}),
        engineCopper = forestryEngine({
            fuel = field("Fuel", "engine.fuelItemId"),
            burn = field("Burn time", "engine.burnTime"),
            ash = field("Ash", "engine.ashProduction", "engine.ashForItem"),
        }),
        engineTin = forestryEngine({
            connected = field("Connected", "engine.isAddedToEnergyNet"),
            storage = field("EU Storage", "engine.energyStored"),
        }),
        engineBronze = forestryEngine({
            burn = field("Burn Progress", "engine.burnTime", "engine.totalTime"),
            shutdown = field("Shut down", "engine.shutdown"),
        }),
    },
    ee = {
        collector = {
            klein = field("Klein points", "kleinPoints"),
            kleinProgress = field("Klein progress", "kleinProgressScaled"),
            fuel = field("Fuel progress", "currentFuelProgress"),
            sun = field("Sun", "currentSunStatus"),
            sunTime = field("Sun time", "collectorSunTime"),
            energy = field("Accumulated", "accumulate"),
            active = field("Active", "isUsingPower"),
        },
        furnace = {
            burn = field("Burn Progress", "furnaceBurnTime", "currentItemBurnTime"),
            cook = field("Cook time", "furnaceCookTime"),
        },
        relay = {
            energy = field("Energy", "relayEnergyScaled"),
            klein = field("Klein star", "klein"),
            accumulate = field("Accumulated", "accumulate"),
            burn = field("Burn time", "burnTimeRemainingScaled"),
            cook = field("Cook progress", "cookProgressScaled"),
            active = field("Sending", "isSending"),
        },
        condenser = {
            energy = field("Energy", "scaledEnergy"),
            display = field("Shown energy", "displayEnergy"),
            progress = field("Item progress", "currentItemProgress"),
            active = field("Condensing", "condenseOn"),
            attraction = field("Attraction", "attractionOn"),
        },
    },
}

function get(module)
    return modules[module]
end

function getProbe(module, probe)
    return modules[module] and modules[module][probe]
end

-- One field of a Buildcraft probe, or all of them without `reading`.
function bc(probe, reading)
    local fields = modules.bc[probe]
    if fields and reading then
        return fields[reading]
    end
    return fields
end
