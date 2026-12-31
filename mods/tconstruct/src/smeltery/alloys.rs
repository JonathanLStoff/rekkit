use super::tank::Tank;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alloy {
    pub output: &'static str,
    pub amount: u32,
    pub inputs: &'static [(&'static str, u32)],
}

pub const ALLOYS: &[Alloy] = &[
    Alloy {
        output: "tconstruct:molten_bronze",
        amount: 64,
        inputs: &[
            ("tconstruct:molten_copper", 48),
            ("tconstruct:molten_tin", 16),
        ],
    },
    Alloy {
        output: "tconstruct:molten_alubrass",
        amount: 64,
        inputs: &[
            ("tconstruct:molten_aluminum", 48),
            ("tconstruct:molten_copper", 16),
        ],
    },
    Alloy {
        output: "tconstruct:molten_alumite",
        amount: 48,
        inputs: &[
            ("tconstruct:molten_aluminum", 80),
            ("tconstruct:molten_iron", 32),
            ("tconstruct:molten_obsidian", 32),
        ],
    },
    Alloy {
        output: "tconstruct:molten_manyullyn",
        amount: 16,
        inputs: &[
            ("tconstruct:molten_cobalt", 16),
            ("tconstruct:molten_ardite", 16),
        ],
    },
    Alloy {
        output: "tconstruct:molten_pig_iron",
        amount: 144,
        inputs: &[
            ("tconstruct:molten_iron", 144),
            ("tconstruct:molten_emerald", 640),
            ("tconstruct:molten_blood", 80),
        ],
    },
    Alloy {
        output: "tconstruct:molten_obsidian",
        amount: 288,
        inputs: &[("minecraft:lava", 1000), ("minecraft:water", 1000)],
    },
];

pub fn step(tank: &mut Tank) {
    for alloy in ALLOYS {
        let spent: u32 = alloy.inputs.iter().map(|&(_, amount)| amount).sum();
        if alloy
            .inputs
            .iter()
            .all(|&(fluid, amount)| tank.amount(fluid) >= amount)
            && tank.total() - spent + alloy.amount <= tank.capacity
        {
            for &(fluid, amount) in alloy.inputs {
                tank.drain(Some(fluid), amount);
            }
            tank.fill(alloy.output, alloy.amount);
        }
    }
}
