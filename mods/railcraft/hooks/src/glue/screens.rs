//! The screens of the alpha and beta machines, one table row per machine. Positions and sources
//! are the originals' (`planning/mods/railcraft.parts/loaders.md`, "Screens of the alpha and
//! beta machines"). Every number a screen shows is read from the block entity's `data`.

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};

/// Which way a bar grows from its anchor.
#[derive(Clone, Copy)]
pub enum Grow {
    /// Left to right: the value is the width.
    Right,
    /// Bottom up: the value is the height and the foot stays on the bottom edge.
    Up,
}

/// A bar or indicator, drawn at its value. The original adds `extra` pixels to the value.
#[derive(Clone, Copy)]
pub struct Bar {
    /// Index into `data` of the length in pixels, already scaled by the machine.
    pub data: usize,
    /// Top left of the whole bar on the screen.
    pub at: [f32; 2],
    /// Top left of the whole bar in the sheet.
    pub from: [f32; 2],
    /// The whole bar. Its growing side is not used (write 0).
    pub size: [f32; 2],
    pub grow: Grow,
    /// Pixels the original adds to the value (+1 for arrows, +2 for flames).
    pub extra: f32,
}

/// A liquid gauge: the fluid, then the frame of the sheet over it.
#[derive(Clone, Copy)]
pub struct Gauge {
    /// Top left of the gauge on the screen.
    pub at: [f32; 2],
    /// Width and height of the gauge.
    pub size: [f32; 2],
    /// Indexes into `data`: `[fluid id, height in pixels already scaled by the machine]`.
    pub data: [usize; 2],
}

/// Numbers and labels drawn as text, besides the title.
#[derive(Clone, Copy)]
pub enum Readout {
    None,
    /// `%3.1f MJ` of `data[data]`, which holds tenths of a MJ.
    Mj {
        at: [f32; 2],
        data: usize,
    },
    /// The turbine's rotor label and its output, `data[0]`, rounded.
    Turbine,
}

#[derive(Clone, Copy)]
pub struct Sheet {
    /// The machine's block without the namespace; the iron tank's row serves its three blocks.
    pub block: &'static str,
    pub title: &'static str,
    pub texture: &'static str,
    pub size: [f32; 2],
    /// Slot places in the block's own slot order. `None` is a slot the screen does not show.
    pub slots: &'static [Option<[f32; 2]>],
    pub gauges: &'static [Gauge],
    pub bars: &'static [Bar],
    /// The flame, drawn after the bars.
    pub flame: Option<Bar>,
    pub readout: Readout,
    /// Top of the player inventory; the hotbar is 58 below it.
    pub inventory_y: f32,
    /// Whether "Inventory" is drawn at `inventory_y - 12`.
    pub inventory_label: bool,
}

/// Data for the coke oven: 0 burn (flame, 0-12), 1 cook (arrow, 0-20), 2 tank fluid id,
/// 3 tank height px (0-47).
const COKE_OVEN: Sheet = Sheet {
    block: "coke_oven",
    title: "Coke Oven",
    texture: "railcraft:gui/gui_coke_oven",
    size: [176.0, 166.0],
    slots: &[
        Some([16.0, 43.0]),
        Some([62.0, 43.0]),
        Some([149.0, 57.0]),
        Some([149.0, 22.0]),
    ],
    gauges: &[Gauge {
        at: [90.0, 24.0],
        size: [48.0, 47.0],
        data: [2, 3],
    }],
    bars: &[Bar {
        data: 1,
        at: [34.0, 43.0],
        from: [176.0, 61.0],
        size: [0.0, 16.0],
        grow: Grow::Right,
        extra: 1.0,
    }],
    flame: Some(Bar {
        data: 0,
        at: [16.0, 38.0],
        from: [176.0, 59.0],
        size: [14.0, 2.0],
        grow: Grow::Up,
        extra: 2.0,
    }),
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the blast furnace: 0 burn (flame, 0-12), 1 cook (arrow, 0-24). The texture is the
/// game's own furnace screen.
const BLAST_FURNACE: Sheet = Sheet {
    block: "blast_furnace",
    title: "Blast Furnace",
    texture: "minecraft:textures/gui/container/furnace.png",
    size: [176.0, 166.0],
    slots: &[Some([56.0, 17.0]), Some([56.0, 53.0]), Some([116.0, 35.0])],
    gauges: &[],
    bars: &[Bar {
        data: 1,
        at: [79.0, 34.0],
        from: [176.0, 14.0],
        size: [0.0, 16.0],
        grow: Grow::Right,
        extra: 1.0,
    }],
    flame: Some(Bar {
        data: 0,
        at: [56.0, 48.0],
        from: [176.0, 12.0],
        size: [14.0, 2.0],
        grow: Grow::Up,
        extra: 2.0,
    }),
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the rolling machine: 0 energy (bar, 0-48 px), 1 progress (arrow, 0-23).
const ROLLING_MACHINE: Sheet = Sheet {
    block: "rolling_machine",
    title: "Rolling Machine",
    texture: "railcraft:gui/gui_rolling",
    size: [176.0, 166.0],
    // Slot 0 is the output at (124, 35). Slots 1-4 are the buffer and are never shown. Slots 5-13
    // are the 3x3 grid. The recipe preview at (93, 27) is not a slot of ours, so nothing is drawn.
    slots: &[
        Some([124.0, 35.0]),
        None,
        None,
        None,
        None,
        Some([30.0, 17.0]),
        Some([48.0, 17.0]),
        Some([66.0, 17.0]),
        Some([30.0, 35.0]),
        Some([48.0, 35.0]),
        Some([66.0, 35.0]),
        Some([30.0, 53.0]),
        Some([48.0, 53.0]),
        Some([66.0, 53.0]),
    ],
    gauges: &[],
    bars: &[
        Bar {
            data: 0,
            at: [157.0, 19.0],
            from: [176.0, 12.0],
            size: [6.0, 48.0],
            grow: Grow::Up,
            extra: 0.0,
        },
        Bar {
            data: 1,
            at: [89.0, 45.0],
            from: [176.0, 0.0],
            size: [0.0, 12.0],
            grow: Grow::Right,
            extra: 1.0,
        },
    ],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the steam oven: 0 tank fluid id, 1 tank height px (0-47), 2 cook (arrow, 0-49).
const STEAM_OVEN: Sheet = Sheet {
    block: "steam_oven",
    title: "Steam Oven",
    texture: "railcraft:gui/gui_steam_oven",
    size: [176.0, 166.0],
    slots: &[
        Some([8.0, 17.0]),
        Some([26.0, 17.0]),
        Some([44.0, 17.0]),
        Some([8.0, 35.0]),
        Some([26.0, 35.0]),
        Some([44.0, 35.0]),
        Some([8.0, 53.0]),
        Some([26.0, 53.0]),
        Some([44.0, 53.0]),
        Some([116.0, 17.0]),
        Some([134.0, 17.0]),
        Some([152.0, 17.0]),
        Some([116.0, 35.0]),
        Some([134.0, 35.0]),
        Some([152.0, 35.0]),
        Some([116.0, 53.0]),
        Some([134.0, 53.0]),
        Some([152.0, 53.0]),
    ],
    gauges: &[Gauge {
        at: [94.0, 20.0],
        size: [16.0, 47.0],
        data: [0, 1],
    }],
    bars: &[Bar {
        data: 2,
        at: [65.0, 67.0],
        from: [176.0, 96.0],
        size: [23.0, 1.0],
        grow: Grow::Up,
        extra: 1.0,
    }],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the rock crusher: 0 energy (bar, 0-48 px), 1 progress (bar, 0-29). No "Inventory".
const ROCK_CRUSHER: Sheet = Sheet {
    block: "rock_crusher",
    title: "Rock Crusher",
    texture: "railcraft:gui/gui_crusher",
    size: [176.0, 166.0],
    slots: &[
        Some([8.0, 21.0]),
        Some([26.0, 21.0]),
        Some([44.0, 21.0]),
        Some([8.0, 39.0]),
        Some([26.0, 39.0]),
        Some([44.0, 39.0]),
        Some([8.0, 57.0]),
        Some([26.0, 57.0]),
        Some([44.0, 57.0]),
        Some([98.0, 21.0]),
        Some([116.0, 21.0]),
        Some([134.0, 21.0]),
        Some([98.0, 39.0]),
        Some([116.0, 39.0]),
        Some([134.0, 39.0]),
        Some([98.0, 57.0]),
        Some([116.0, 57.0]),
        Some([134.0, 57.0]),
    ],
    gauges: &[],
    bars: &[
        Bar {
            data: 0,
            at: [157.0, 23.0],
            from: [176.0, 53.0],
            size: [6.0, 48.0],
            grow: Grow::Up,
            extra: 0.0,
        },
        Bar {
            data: 1,
            at: [64.0, 20.0],
            from: [176.0, 0.0],
            size: [0.0, 53.0],
            grow: Grow::Right,
            extra: 1.0,
        },
    ],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: false,
};

/// Data for the turbine: 0 output, rounded.
const TURBINE: Sheet = Sheet {
    block: "turbine",
    title: "Turbine",
    texture: "railcraft:gui/gui_single_slot",
    size: [176.0, 140.0],
    slots: &[Some([60.0, 24.0])],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::Turbine,
    inventory_y: 58.0,
    inventory_label: false,
};

/// Data for the water tank and the iron tank: 0 tank fluid id, 1 tank height px (0-47).
const WATER_TANK: Sheet = Sheet {
    block: "tank_water",
    title: "Water Tank",
    texture: "railcraft:gui/gui_tank_water",
    size: [176.0, 166.0],
    slots: &[Some([116.0, 21.0]), Some([116.0, 56.0])],
    gauges: &[Gauge {
        at: [35.0, 23.0],
        size: [48.0, 47.0],
        data: [0, 1],
    }],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

const IRON_TANK: Sheet = Sheet {
    block: "tank_iron",
    title: "Iron Tank",
    ..WATER_TANK
};

/// Data for the solid boiler: 0 water fluid id, 1 water height px, 2 steam fluid id,
/// 3 steam height px, 4 heat (bar, 0-43), 5 burn (flame, 0-12).
const BOILER_SOLID: Sheet = Sheet {
    block: "boiler_firebox_solid",
    title: "Steam Boiler",
    texture: "railcraft:gui/gui_boiler_solid",
    size: [176.0, 166.0],
    slots: &[
        Some([143.0, 21.0]),
        Some([143.0, 56.0]),
        Some([62.0, 39.0]),
        Some([89.0, 20.0]),
        Some([89.0, 38.0]),
        Some([89.0, 56.0]),
    ],
    gauges: &[
        Gauge {
            at: [116.0, 23.0],
            size: [16.0, 47.0],
            data: [0, 1],
        },
        Gauge {
            at: [17.0, 23.0],
            size: [16.0, 47.0],
            data: [2, 3],
        },
    ],
    bars: &[Bar {
        data: 4,
        at: [40.0, 25.0],
        from: [176.0, 61.0],
        size: [6.0, 43.0],
        grow: Grow::Up,
        extra: 0.0,
    }],
    flame: Some(Bar {
        data: 5,
        at: [62.0, 34.0],
        from: [176.0, 59.0],
        size: [14.0, 2.0],
        grow: Grow::Up,
        extra: 2.0,
    }),
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the liquid boiler: 0 water fluid id, 1 water height px, 2 steam fluid id,
/// 3 steam height px, 4 fuel fluid id, 5 fuel height px, 6 heat (bar, 0-43), 7 burn (flame, 0-12).
const BOILER_LIQUID: Sheet = Sheet {
    block: "boiler_firebox_liquid",
    title: "Steam Boiler",
    texture: "railcraft:gui/gui_boiler_liquid",
    size: [176.0, 166.0],
    slots: &[Some([143.0, 21.0]), Some([143.0, 56.0])],
    gauges: &[
        Gauge {
            at: [116.0, 23.0],
            size: [16.0, 47.0],
            data: [0, 1],
        },
        Gauge {
            at: [17.0, 23.0],
            size: [16.0, 47.0],
            data: [2, 3],
        },
        Gauge {
            at: [89.0, 23.0],
            size: [16.0, 47.0],
            data: [4, 5],
        },
    ],
    bars: &[Bar {
        data: 6,
        at: [40.0, 25.0],
        from: [176.0, 61.0],
        size: [6.0, 43.0],
        grow: Grow::Up,
        extra: 0.0,
    }],
    flame: Some(Bar {
        data: 7,
        at: [62.0, 50.0],
        from: [176.0, 59.0],
        size: [14.0, 2.0],
        grow: Grow::Up,
        extra: 2.0,
    }),
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// Data for the low and high steam engines: 0 steam fluid id, 1 steam height px, 2 energy
/// (bar, 0-43), 3 output in tenths of a MJ. No slots: the menu has one, hidden.
const ENGINE_STEAM_LOW: Sheet = Sheet {
    block: "engine_steam_low",
    title: "Commercial Steam Engine",
    texture: "railcraft:gui/gui_engine_steam",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[Gauge {
        at: [71.0, 23.0],
        size: [16.0, 47.0],
        data: [0, 1],
    }],
    bars: &[Bar {
        data: 2,
        at: [94.0, 25.0],
        from: [176.0, 47.0],
        size: [6.0, 43.0],
        grow: Grow::Up,
        extra: 0.0,
    }],
    flame: None,
    readout: Readout::Mj {
        at: [120.0, 40.0],
        data: 3,
    },
    inventory_y: 84.0,
    inventory_label: true,
};

const ENGINE_STEAM_HIGH: Sheet = Sheet {
    block: "engine_steam_high",
    title: "Industrial Steam Engine",
    ..ENGINE_STEAM_LOW
};

/// Data for the steam locomotive: 0 steam fluid id, 1 steam height px, 2 water fluid id, 3 water height px,
/// 4 heat (bar, 0-43). Slots are ContainerLocomotiveSteam's: 0 water in, 1 water out, 2 burn, 3-5 fuel.
/// Its menu is not opened yet: a cart has no block entity to open it from.
const STEAM_LOCOMOTIVE: Sheet = Sheet {
    block: "steam_locomotive",
    title: "Steam Locomotive",
    texture: "railcraft:gui/gui_locomotive_steam",
    size: [205.0, 166.0],
    slots: &[
        Some([143.0, 21.0]),
        Some([143.0, 56.0]),
        Some([62.0, 39.0]),
        Some([89.0, 20.0]),
        Some([89.0, 38.0]),
        Some([89.0, 56.0]),
    ],
    gauges: &[
        Gauge {
            at: [17.0, 23.0],
            size: [16.0, 47.0],
            data: [0, 1],
        },
        Gauge {
            at: [116.0, 23.0],
            size: [16.0, 47.0],
            data: [2, 3],
        },
    ],
    bars: &[Bar {
        data: 4,
        at: [40.0, 25.0],
        from: [176.0, 61.0],
        size: [6.0, 43.0],
        grow: Grow::Up,
        extra: 0.0,
    }],
    flame: None,
    readout: Readout::None,
    inventory_y: 123.0,
    inventory_label: true,
};

/// Data for the hobby engine: 0 steam fluid id, 1 steam height px, 2 water fluid id,
/// 3 water height px, 4 heat (bar, 0-43), 5 energy (bar, 0-43), 6 burn (flame, 0-12),
/// 7 output in tenths of a MJ.
const ENGINE_HOBBY: Sheet = Sheet {
    block: "engine_steam_hobby",
    title: "Hobbyist's Steam Engine",
    texture: "railcraft:gui/gui_engine_hobby",
    size: [176.0, 166.0],
    slots: &[Some([62.0, 39.0]), Some([143.0, 21.0]), Some([143.0, 56.0])],
    gauges: &[
        Gauge {
            at: [17.0, 23.0],
            size: [16.0, 47.0],
            data: [0, 1],
        },
        Gauge {
            at: [107.0, 23.0],
            size: [16.0, 47.0],
            data: [2, 3],
        },
    ],
    bars: &[
        Bar {
            data: 4,
            at: [40.0, 25.0],
            from: [176.0, 61.0],
            size: [6.0, 43.0],
            grow: Grow::Up,
            extra: 0.0,
        },
        Bar {
            data: 5,
            at: [94.0, 25.0],
            from: [182.0, 61.0],
            size: [6.0, 43.0],
            grow: Grow::Up,
            extra: 0.0,
        },
    ],
    flame: Some(Bar {
        data: 6,
        at: [62.0, 34.0],
        from: [176.0, 59.0],
        size: [14.0, 2.0],
        grow: Grow::Up,
        extra: 2.0,
    }),
    readout: Readout::Mj {
        at: [55.0, 60.0],
        data: 7,
    },
    inventory_y: 84.0,
    inventory_label: true,
};

/// The item loader's and unloader's 9 buffer slots; the filters are phantoms the glue draws (contract `loader_item`).
/// The world anchor's one-slot screen (`GuiWorldAnchor`): the pearl slot; the minutes left are not drawn.
const WORLD_ANCHOR: Sheet = Sheet {
    block: "world_anchor",
    title: "World Anchor",
    texture: "railcraft:gui/gui_single_slot",
    size: [176.0, 140.0],
    slots: &[Some([60.0, 24.0])],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: true,
};

/// The feed station's one-slot screen (`GuiFeedStation`): the food slot.
const FEED_STATION: Sheet = Sheet {
    block: "feed_station",
    title: "Feed Station",
    texture: "railcraft:gui/gui_single_slot",
    size: [176.0, 140.0],
    slots: &[Some([60.0, 24.0])],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: true,
};

const ITEM_LOADER: Sheet = Sheet {
    block: "loader_item",
    title: "Item Loader",
    texture: "railcraft:gui/gui_item_loader",
    size: [176.0, 166.0],
    slots: &[
        Some([116.0, 26.0]),
        Some([134.0, 26.0]),
        Some([152.0, 26.0]),
        Some([116.0, 44.0]),
        Some([134.0, 44.0]),
        Some([152.0, 44.0]),
        Some([116.0, 62.0]),
        Some([134.0, 62.0]),
        Some([152.0, 62.0]),
    ],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// The item detector: no buffer; its buttons and nine phantom filters are drawn by `glue/detectors.rs`.
const DETECTOR_ITEM: Sheet = Sheet {
    block: "detector_item",
    title: "Detector - Item",
    texture: "railcraft:gui/gui_detector_item",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// The advanced detector: nine cart filters, drawn by `glue/detectors.rs`.
const DETECTOR_ADVANCED: Sheet = Sheet {
    block: "detector_advanced",
    title: "Detector - Advanced",
    texture: "railcraft:gui/gui_detector_advanced",
    size: [176.0, 140.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: false,
};

/// The tank detector: one liquid filter and the level button, drawn by `glue/detectors.rs`.
const DETECTOR_TANK: Sheet = Sheet {
    block: "detector_tank",
    title: "Detector - Tank",
    texture: "railcraft:gui/gui_detector_tank",
    size: [176.0, 140.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: false,
};

/// The switch motor's aspect screen (GuiAspectAction): five toggles drawn by glue/signals.rs. Horizon
/// always draws the player inventory, which the original's 88-pixel panel does not have (a gap).
const SWITCH_MOTOR: Sheet = Sheet {
    block: "switch_motor",
    title: "Switch on Aspect",
    texture: "railcraft:gui/gui_basic",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: false,
};

/// The animal detector (GuiBasic 256 wide): seven toggles, drawn by `glue/detectors.rs`. Horizon always draws the
/// player inventory, which these panels lack (a gap, as the switch motor's).
const DETECTOR_ANIMAL: Sheet = Sheet {
    block: "detector_animal",
    title: "Detector - Animal",
    texture: "railcraft:gui/gui_long",
    size: [256.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: false,
};

/// The sheep detector: one wool filter.
const DETECTOR_SHEEP: Sheet = Sheet {
    block: "detector_sheep",
    title: "Detector - Sheep",
    texture: "railcraft:gui/gui_single_slot",
    size: [176.0, 140.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: false,
};

/// The villager detector: a profession and four modes.
const DETECTOR_VILLAGER: Sheet = Sheet {
    block: "detector_villager",
    title: "Detector - Villager",
    texture: "railcraft:gui/gui_detector_villager",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: false,
};

/// The train detector: its size buttons and readout.
const DETECTOR_TRAIN: Sheet = Sheet {
    block: "detector_train",
    title: "Detector - Train",
    texture: "railcraft:gui/gui_basic",
    size: [176.0, 166.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: false,
};

/// The locomotive detector: two colour filters.
const DETECTOR_LOCOMOTIVE: Sheet = Sheet {
    block: "detector_locomotive",
    title: "Detector - Locomotive",
    texture: "railcraft:gui/gui_double_slot",
    size: [176.0, 170.0],
    slots: &[],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 88.0,
    inventory_label: true,
};

/// The item unloader: the same buffer; it has no filters (spec section 3).
const ITEM_UNLOADER: Sheet = Sheet {
    block: "unloader_item",
    title: "Item Unloader",
    ..ITEM_LOADER
};

/// The cart dispenser's 3 cart slots (contract `dispenser_cart`).
const CART_DISPENSER: Sheet = Sheet {
    block: "dispenser_cart",
    title: "Cart Dispenser",
    texture: "railcraft:gui/gui_dispenser_cart",
    size: [176.0, 140.0],
    slots: &[Some([62.0, 24.0]), Some([80.0, 24.0]), Some([98.0, 24.0])],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 58.0,
    inventory_label: false,
};

/// The train dispenser's 18 buffer slots, two rows of nine; the pattern is phantom (contract `dispenser_train`).
const TRAIN_DISPENSER: Sheet = Sheet {
    block: "dispenser_train",
    title: "Train Dispenser",
    texture: "railcraft:gui/gui_dispenser_train",
    size: [176.0, 198.0],
    slots: &[
        Some([8.0, 67.0]),
        Some([26.0, 67.0]),
        Some([44.0, 67.0]),
        Some([62.0, 67.0]),
        Some([80.0, 67.0]),
        Some([98.0, 67.0]),
        Some([116.0, 67.0]),
        Some([134.0, 67.0]),
        Some([152.0, 67.0]),
        Some([8.0, 85.0]),
        Some([26.0, 85.0]),
        Some([44.0, 85.0]),
        Some([62.0, 85.0]),
        Some([80.0, 85.0]),
        Some([98.0, 85.0]),
        Some([116.0, 85.0]),
        Some([134.0, 85.0]),
        Some([152.0, 85.0]),
    ],
    gauges: &[],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 111.0,
    inventory_label: false,
};

/// The liquid loader's two container slots; its tank gauge reads the block's data (contract `loader_liquid`).
const LIQUID_LOADER: Sheet = Sheet {
    block: "loader_liquid",
    title: "Liquid Loader",
    texture: "railcraft:gui/gui_liquid_loader",
    size: [176.0, 166.0],
    slots: &[Some([134.0, 21.0]), Some([134.0, 56.0])],
    gauges: &[Gauge {
        at: [17.0, 23.0],
        size: [16.0, 47.0],
        data: [0, 1],
    }],
    bars: &[],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// The liquid unloader: the same tank and container slots (contract `unloader_liquid`).
const LIQUID_UNLOADER: Sheet = Sheet {
    block: "unloader_liquid",
    title: "Liquid Unloader",
    texture: "railcraft:gui/gui_liquid_unloader",
    ..LIQUID_LOADER
};

/// The energy loader's charge, battery and four upgrade slots; the bar is data 3 (contract `loader_energy`).
const ENERGY_LOADER: Sheet = Sheet {
    block: "loader_energy",
    title: "Energy Loader",
    texture: "railcraft:gui/gui_energy_loader",
    size: [176.0, 166.0],
    slots: &[
        Some([8.0, 17.0]),
        Some([8.0, 53.0]),
        Some([152.0, 8.0]),
        Some([152.0, 26.0]),
        Some([152.0, 44.0]),
        Some([152.0, 62.0]),
    ],
    gauges: &[],
    bars: &[Bar {
        data: 3,
        at: [31.0, 34.0],
        from: [176.0, 14.0],
        size: [24.0, 17.0],
        grow: Grow::Right,
        extra: 0.0,
    }],
    flame: None,
    readout: Readout::None,
    inventory_y: 84.0,
    inventory_label: true,
};

/// The energy unloader: the same slots and bar (contract `unloader_energy`).
const ENERGY_UNLOADER: Sheet = Sheet {
    block: "unloader_energy",
    title: "Energy Unloader",
    ..ENERGY_LOADER
};

static SHEETS: &[&Sheet] = &[
    &COKE_OVEN,
    &BLAST_FURNACE,
    &ROLLING_MACHINE,
    &STEAM_OVEN,
    &ROCK_CRUSHER,
    &TURBINE,
    &WATER_TANK,
    &IRON_TANK,
    &BOILER_SOLID,
    &BOILER_LIQUID,
    &ENGINE_STEAM_LOW,
    &ENGINE_STEAM_HIGH,
    &ENGINE_HOBBY,
    &STEAM_LOCOMOTIVE,
    &WORLD_ANCHOR,
    &FEED_STATION,
    &ITEM_LOADER,
    &ITEM_UNLOADER,
    &CART_DISPENSER,
    &TRAIN_DISPENSER,
    &LIQUID_LOADER,
    &LIQUID_UNLOADER,
    &ENERGY_LOADER,
    &ENERGY_UNLOADER,
    &DETECTOR_ITEM,
    &DETECTOR_ADVANCED,
    &DETECTOR_TANK,
    &SWITCH_MOTOR,
    &DETECTOR_ANIMAL,
    &DETECTOR_SHEEP,
    &DETECTOR_VILLAGER,
    &DETECTOR_TRAIN,
    &DETECTOR_LOCOMOTIVE,
];

/// The menus that exist, `railcraft:slots_N`.
const MENUS: [usize; 11] = [1, 2, 3, 4, 6, 9, 11, 13, 14, 18, 27];

/// The smallest menu that holds `count` slots (at least one).
fn menu(count: usize) -> usize {
    MENUS
        .into_iter()
        .find(|&n| n >= count.max(1))
        .expect("no railcraft menu holds this many slots")
}

pub fn sheet(block: &str) -> Option<&'static Sheet> {
    SHEETS.iter().copied().find(|sheet| sheet.block == block)
}

pub fn screen(sheet: &Sheet) -> Screen {
    let mut slots = sheet.slots.to_vec();
    slots.resize(menu(slots.len()), None);
    Screen {
        width: sheet.size[0],
        height: sheet.size[1],
        slots,
        inventory_x: 8.0,
        inventory_y: sheet.inventory_y,
        own_labels: true,
        ..Screen::default()
    }
}

/// A fluid id from a gauge's data: 0 none, 1 water, 2 steam, 3 creosote, 4 lava, 5 BuildRust
/// oil, 6 BuildRust fuel.
fn fluid(id: i32) -> Option<&'static str> {
    Some(match id {
        1 => "minecraft:water",
        2 => "railcraft:steam",
        3 => "railcraft:creosote",
        4 => "minecraft:lava",
        5 => "buildrust:oil",
        6 => "buildrust:fuel",
        _ => return None,
    })
}

fn gauge(page: &mut Page, sheet: &Sheet, gauge: &Gauge, value: &impl Fn(usize) -> i32) {
    let [x, y] = gauge.at;
    let [w, h] = gauge.size;
    if let Some(name) = fluid(value(gauge.data[0])) {
        let height = value(gauge.data[1]).clamp(0, h as i32) as f32;
        if height > 0.0 {
            let mut column = 0.0;
            while column < w {
                page.fluid(name, [x + column, y + h], height);
                column += 16.0;
            }
        }
    }
    page.part([x, y], [sheet.size[0], 0.0], [w, h]);
}

fn bar(page: &mut Page, bar: &Bar, value: &impl Fn(usize) -> i32) {
    let length = value(bar.data);
    if length <= 0 {
        return;
    }
    let length = length as f32 + bar.extra;
    let [x, y] = bar.at;
    let [u, v] = bar.from;
    let [w, h] = bar.size;
    match bar.grow {
        Grow::Right => page.part([x, y], [u, v], [length, h]),
        Grow::Up => page.part([x, y + h - length], [u, v + h - length], [w, length]),
    }
}

/// Draws the screen of `sheet` over its texture.
pub fn draw(sheet: &Sheet, event: &mut ScreenDrawV2Event<'_>) {
    let data = event.data.to_vec();
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    for part in sheet.gauges {
        gauge(&mut page, sheet, part, &value);
    }
    for part in sheet.bars {
        bar(&mut page, part, &value);
    }
    if let Some(flame) = &sheet.flame {
        bar(&mut page, flame, &value);
    }
    page.title(sheet.title, sheet.size[0], 6.0);
    if sheet.inventory_label {
        page.text("Inventory", [8.0, sheet.inventory_y - 12.0], LABEL);
    }
    match sheet.readout {
        Readout::None => {}
        Readout::Mj { at, data } => {
            page.text(&format!("{:3.1} MJ", value(data) as f32 / 10.0), at, LABEL);
        }
        Readout::Turbine => {
            page.text("Rotor", [20.0, 29.0], LABEL);
            page.text(&format!("Output: {}", value(0)), [95.0, 29.0], LABEL);
        }
    }
}

/// Gives `block` the machine's slots and its menu `railcraft:slots_N`. `sides` are the slots
/// reached from below, from above and from the four sides.
pub fn container(r: &mut dyn Registrar, block: &str, sheet: &Sheet, sides: [&[usize]; 3]) {
    let block = r.block_key(&super::id(block));
    let own = sheet.slots.len();
    let count = menu(own);
    let [below, above, around] = sides.map(<[usize]>::to_vec);
    let around = std::array::from_fn::<_, 4, _>(|_| around.clone());
    let [north, south, west, east] = around;
    r.block_container(
        &block,
        ModContainer {
            slots: count,
            menu: Some(format!("railcraft:slots_{count}").as_str().into()),
            inputs: (0..own).collect(),
            outputs: (0..own).collect(),
            faces: [below, above, north, south, west, east],
        },
    );
}
