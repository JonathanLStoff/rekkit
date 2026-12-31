//! What a side of the farm grows (`IFarmLogic`): the soil it lays, what it plants and what it takes.

use super::controller::{Farm, GERMLINGS, RESOURCES};
use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Arboreal,
    Peat,
    Cereal,
    Vegetable,
    Infernal,
    Shroom,
    Orchard,
    Succulent,
    Reeds,
    Gourd,
    Cocoa,
    Rubber,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Logic {
    pub kind: Kind,
    pub manual: bool,
}

/// The four ways a farm works, in the order of a board's circuits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    North,
    East,
    South,
    West,
}

impl Way {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn step(self, by: i32) -> Pos {
        match self {
            Self::North => [0, 0, -by],
            Self::East => [by, 0, 0],
            Self::South => [0, 0, by],
            Self::West => [-by, 0, 0],
        }
    }

    /// The way a side's rows run along the farm.
    pub fn along(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }
}

/// The blocks a farm's fields stand on (`FarmHelper.bricks`).
pub fn brick(world: &dyn World, at: Pos) -> bool {
    matches!(
        world.block(at).as_str(),
        "minecraft:bricks"
            | "minecraft:stone_bricks"
            | "minecraft:mossy_stone_bricks"
            | "minecraft:cracked_stone_bricks"
            | "minecraft:chiseled_stone_bricks"
            | "minecraft:sandstone"
            | "minecraft:cut_sandstone"
            | "minecraft:chiseled_sandstone"
            | "minecraft:nether_bricks"
            | "minecraft:quartz_block"
            | "minecraft:chiseled_quartz_block"
            | "minecraft:quartz_pillar"
    )
}

impl Logic {
    pub fn name(self) -> &'static str {
        match (self.kind, self.manual) {
            (Kind::Arboreal, _) => "Managed Arboretum",
            (Kind::Peat, false) => "Managed Peat Bog",
            (Kind::Peat, true) => "Manual Peat Bog",
            (Kind::Cereal, false) => "Managed Farm",
            (Kind::Cereal, true) => "Manual Farm",
            (Kind::Vegetable, false) => "Managed Vegetable Farm",
            (Kind::Vegetable, true) => "Manual Vegetable Farm",
            (Kind::Infernal, _) => "Managed Infernal Farm",
            (Kind::Shroom, false) => "Managed Shroom Farm",
            (Kind::Shroom, true) => "Manual Shroom Farm",
            (Kind::Orchard, _) => "Orchard",
            (Kind::Succulent, false) => "Managed Succulent Farm",
            (Kind::Succulent, true) => "Manual Succulent Farm",
            (Kind::Reeds, false) => "Managed Reed Farm",
            (Kind::Reeds, true) => "Manual Reed Farm",
            (Kind::Gourd, _) => "Gourd Farm",
            (Kind::Cocoa, _) => "Cocoa Plantation",
            (Kind::Rubber, _) => "Rubber Plantation",
        }
    }

    /// The texture its icon in the farm's screen shows.
    pub fn icon(self) -> &'static str {
        match self.kind {
            Kind::Arboreal => "minecraft:block/oak_sapling",
            Kind::Peat => "forestry:item/peat",
            Kind::Cereal => "minecraft:item/wheat",
            Kind::Vegetable => "minecraft:item/carrot",
            Kind::Infernal => "minecraft:item/nether_wart",
            Kind::Shroom => "minecraft:block/brown_mushroom_block",
            Kind::Orchard => "forestry:item/fruit_cherry",
            Kind::Succulent => "minecraft:item/green_dye",
            Kind::Reeds => "minecraft:item/sugar_cane",
            Kind::Gourd => "minecraft:item/melon_slice",
            Kind::Cocoa => "minecraft:item/cocoa_beans",
            Kind::Rubber => "minecraft:item/slime_ball",
        }
    }

    pub fn fertilizer(self) -> i32 {
        match self.kind {
            Kind::Peat => 2,
            Kind::Cereal | Kind::Vegetable => 5,
            Kind::Shroom | Kind::Infernal => 20,
            Kind::Rubber => 40,
            Kind::Cocoa => 120,
            _ => 10,
        }
    }

    pub fn water(self, hydration: f32) -> u32 {
        let base = match self.kind {
            Kind::Infernal => return 0,
            Kind::Succulent => return 1,
            Kind::Arboreal => 10.0,
            Kind::Shroom => 80.0,
            Kind::Orchard | Kind::Gourd => 40.0,
            Kind::Rubber => 5.0,
            _ => 20.0,
        };
        (base * hydration) as u32
    }

    /// The item its soil is laid from.
    fn resource(self) -> Option<&'static str> {
        match self.kind {
            Kind::Arboreal | Kind::Cereal | Kind::Vegetable => Some(DIRT),
            Kind::Shroom => Some("minecraft:mycelium"),
            Kind::Peat => Some(BOG),
            Kind::Infernal => Some("minecraft:soul_sand"),
            _ => None,
        }
    }

    pub fn accepts_resource(self, item: &str) -> bool {
        match self.kind {
            Kind::Reeds => !self.manual && matches!(item, "minecraft:sand" | DIRT),
            Kind::Succulent => !self.manual && item == "minecraft:sand",
            _ => self.resource() == Some(item),
        }
    }

    pub fn accepts_germling(self, world: &dyn World, item: &str) -> bool {
        match self.kind {
            Kind::Arboreal => sapling(world, item),
            Kind::Cereal => item == "minecraft:wheat_seeds",
            Kind::Vegetable => matches!(item, "minecraft:potato" | "minecraft:carrot"),
            Kind::Infernal => item == "minecraft:nether_wart",
            Kind::Shroom => matches!(item, "minecraft:red_mushroom" | "minecraft:brown_mushroom"),
            Kind::Reeds => !self.manual && item == "minecraft:sugar_cane",
            Kind::Succulent => !self.manual && item == "minecraft:cactus",
            Kind::Cocoa => item == "minecraft:cocoa_beans",
            _ => false,
        }
    }

    fn accepts_windfall(self, item: &str) -> bool {
        self.kind == Kind::Arboreal
            && matches!(item, "minecraft:apple" | "minecraft:cocoa_beans" | RESIN)
    }

    /// The ground a plant of this side may stand on.
    fn soil(self, world: &dyn World, at: Pos) -> bool {
        let block = world.block(at);
        match self.kind {
            Kind::Arboreal => block == HUMUS,
            Kind::Shroom => block == "minecraft:mycelium",
            Kind::Infernal => block == "minecraft:soul_sand",
            Kind::Peat => matches!(block.as_str(), BOG | "forestry:soil_peat"),
            _ => block == FARMLAND,
        }
    }

    /// Lays soil, waters it or plants, for one row of a field. True if it did any of it.
    pub fn cultivate(
        self,
        farm: &mut Farm,
        world: &mut dyn World,
        way: Way,
        from: Pos,
        extent: i32,
    ) -> bool {
        let row = |i: i32, up: i32| add(add(from, way.along().step(i)), [0, up, 0]);
        match self.kind {
            Kind::Cereal | Kind::Vegetable | Kind::Peat => {
                self.lay_watered(farm, world, way, from, extent)
                    || (!self.manual
                        && (0..extent)
                            .take_while(|&i| brick(world, row(i, -1)))
                            .collect::<Vec<_>>()
                            .into_iter()
                            .any(|i| self.flood(farm, world, way, row(i, 0))))
                    || (self.kind != Kind::Peat
                        && (0..extent).any(|i| {
                            open(world, row(i, 1))
                                && !water_source(world, row(i, 1))
                                && self.soil(world, row(i, 0))
                                && number(world, row(i, 0), "moisture") > 0
                                && self.plant(farm, world, row(i, 1))
                        }))
            }
            Kind::Arboreal | Kind::Shroom | Kind::Infernal => {
                if self.lay_dry(farm, world, way, from, extent) {
                    return true;
                }
                let free = (0..extent).find(|&i| {
                    let bare = if self.kind == Kind::Infernal {
                        open(world, row(i, 1))
                    } else {
                        air(world, row(i, 1))
                    };
                    bare && self.soil(world, row(i, 0))
                });
                free.is_some_and(|i| self.plant(farm, world, row(i, 1)))
            }
            Kind::Cocoa => {
                let i = farm.turn(from, extent, true);
                self.hang_cocoa(farm, world, row(i, 1))
            }
            _ => false,
        }
    }

    /// `FarmLogicWatered.maintainSoil`.
    fn lay_watered(
        self,
        farm: &mut Farm,
        world: &mut dyn World,
        way: Way,
        from: Pos,
        extent: i32,
    ) -> bool {
        let Some(resource) = self.resource() else {
            return false;
        };
        for i in 0..extent {
            let at = add(from, way.along().step(i));
            if !brick(world, add(at, [0, -1, 0])) {
                break;
            }
            if self.soil(world, at) || farm.find(RESOURCES, resource).is_none() {
                continue;
            }
            if !open(world, at) {
                let drops = world.drops(at);
                farm.produce_of(way).extend(drops);
                world.destroy(at);
                return self.lay(farm, world, at);
            }
            if self.manual || !water_source(world, at) {
                return (!self.manual && self.flood(farm, world, way, at))
                    || self.lay(farm, world, at);
            }
        }
        false
    }

    /// `FarmLogicHomogeneous.maintainSoil`.
    fn lay_dry(
        self,
        farm: &mut Farm,
        world: &mut dyn World,
        way: Way,
        from: Pos,
        extent: i32,
    ) -> bool {
        let Some(resource) = self.resource() else {
            return false;
        };
        if farm.find(RESOURCES, resource).is_none() {
            return false;
        }
        for i in 0..extent {
            let at = add(from, way.along().step(i));
            if brick(world, at) {
                break;
            }
            if self.soil(world, at) {
                continue;
            }
            if !brick(world, add(at, [0, -1, 0])) {
                break;
            }
            let drops = world.drops(at);
            farm.produce_of(way).extend(drops);
            return self.lay(farm, world, at);
        }
        false
    }

    fn lay(self, farm: &mut Farm, world: &mut dyn World, at: Pos) -> bool {
        let slot = self
            .resource()
            .and_then(|resource| farm.find(RESOURCES, resource));
        let Some(slot) = slot else {
            return false;
        };
        let ground = match self.kind {
            Kind::Arboreal => HUMUS,
            Kind::Shroom => "minecraft:mycelium",
            Kind::Infernal => "minecraft:soul_sand",
            Kind::Peat => BOG,
            _ => FARMLAND,
        };
        world.set(at, ground, &[]);
        use_one(&mut farm.slots[slot]);
        true
    }

    /// `trySetWater`: one source among its 5 x 5, never beside a hole.
    fn flood(self, farm: &mut Farm, world: &mut dyn World, way: Way, at: Pos) -> bool {
        if farm.water < 1000 {
            return false;
        }
        let near = (-2..=2).any(|dx| (-2..=2).any(|dz| world.block(add(at, [dx, 0, dz])) == WATER));
        let open_x = [-1, 1].iter().any(|&d| air(world, add(at, [d, 0, 0])));
        let open_z = [-1, 1].iter().any(|&d| air(world, add(at, [0, 0, d])));
        if near || open_x || open_z {
            return false;
        }
        let drops = world.drops(at);
        farm.produce_of(way).extend(drops);
        world.set(at, WATER, &[("level", "0")]);
        farm.water -= 1000;
        true
    }

    /// The first germling this side takes is planted (`plantGermling`).
    fn plant(self, farm: &mut Farm, world: &mut dyn World, at: Pos) -> bool {
        let slot = GERMLINGS.clone().find(|&slot| {
            let stack = farm.slots[slot].as_ref();
            stack.is_some_and(|stack| self.accepts_germling(world, &stack.item_id))
        });
        let Some(slot) = slot else {
            return false;
        };
        let seed = farm.slots[slot].as_ref().map(|stack| stack.item_id.clone());
        let Some((block, properties)) = seed.and_then(|seed| sown(world, &seed)) else {
            return false;
        };
        let planted = world.set(at, &block, properties);
        if planted {
            use_one(&mut farm.slots[slot]);
        }
        planted
    }

    /// Cocoa on the first free side of a jungle trunk, at most one log up.
    fn hang_cocoa(self, farm: &mut Farm, world: &mut dyn World, from: Pos) -> bool {
        const SIDES: [(Pos, &str); 4] = [
            ([0, 0, -1], "south"),
            ([0, 0, 1], "north"),
            ([-1, 0, 0], "east"),
            ([1, 0, 0], "west"),
        ];
        let Some(slot) = farm.find(GERMLINGS, "minecraft:cocoa_beans") else {
            return false;
        };
        for up in 0..=1 {
            let log = add(from, [0, up, 0]);
            if !world.tagged(log, "minecraft:jungle_logs") {
                break;
            }
            for (side, facing) in SIDES {
                let at = add(log, side);
                if air(world, at) {
                    let hung = world.set(at, "minecraft:cocoa", &[("facing", facing)]);
                    if hung {
                        use_one(&mut farm.slots[slot]);
                    }
                    return hung;
                }
            }
        }
        false
    }

    /// The crops of one row that are ready.
    pub fn harvest(
        self,
        farm: &mut Farm,
        world: &dyn World,
        way: Way,
        from: Pos,
        extent: i32,
    ) -> Vec<Crop> {
        let row = |i: i32, up: i32| add(add(from, way.along().step(i)), [0, up, 0]);
        let each = |up: i32, wanted: &dyn Fn(Pos) -> Option<Crop>| {
            (0..extent).filter_map(|i| wanted(row(i, up))).collect()
        };
        let stack_of = |block: &'static str| {
            move |at: Pos| {
                let top = add(at, [0, 2, 0]);
                (world.block(top) == block).then(|| Crop::new(world, top))
            }
        };
        match self.kind {
            Kind::Peat => each(0, &|at| peat(world, at).then(|| Crop::new(world, at))),
            Kind::Cereal | Kind::Vegetable | Kind::Infernal => each(1, &|at| {
                let wanted = match self.kind {
                    Kind::Cereal => ["minecraft:wheat", ""],
                    Kind::Vegetable => ["minecraft:potatoes", "minecraft:carrots"],
                    _ => ["minecraft:nether_wart", ""],
                };
                let mine = wanted.contains(&world.block(at).as_str());
                (mine && ripe(world, at)).then(|| Crop::new(world, at))
            }),
            Kind::Reeds => each(1, &stack_of("minecraft:sugar_cane")),
            Kind::Succulent => each(1, &stack_of("minecraft:cactus")),
            Kind::Gourd => each(1, &|at| {
                let block = world.block(at);
                let fruit = matches!(block.as_str(), "minecraft:pumpkin" | "minecraft:melon");
                fruit.then(|| Crop::new(world, at))
            }),
            Kind::Arboreal | Kind::Shroom => {
                let at = row(farm.turn(from, extent, false), 1);
                self.fell(world, at)
            }
            Kind::Orchard => {
                let at = row(farm.turn(from, extent, false), 1);
                orchard(world, at)
            }
            Kind::Cocoa => {
                let at = row(farm.turn(from, extent, false), 1);
                pods(world, at)
            }
            Kind::Rubber => {
                let at = row(farm.turn(from, extent, false), 1);
                let trunk = (0..100).map(|up| add(at, [0, up, 0]));
                trunk
                    .take_while(|&at| world.block(at) == RUBBER_WOOD)
                    .filter(|&at| wet_hole(world, at).is_some())
                    .map(|at| Crop::new(world, at))
                    .collect()
            }
        }
    }

    /// A whole tree, or a whole giant mushroom, from the block it was found at.
    fn fell(self, world: &dyn World, start: Pos) -> Vec<Crop> {
        const REACH: i32 = 20;
        let is_crop = |at: Pos| {
            if self.kind == Kind::Arboreal {
                return wood(world, at);
            }
            let block = world.block(at);
            matches!(
                block.as_str(),
                "minecraft:brown_mushroom_block"
                    | "minecraft:red_mushroom_block"
                    | "minecraft:mushroom_stem"
            )
        };
        if !is_crop(start) {
            return Vec::new();
        }
        let mut seen = HashSet::from([start]);
        let mut found = vec![start];
        let mut next = 0;
        while let Some(&at) = found.get(next) {
            next += 1;
            for i in 0..27 {
                let near = add(at, [i / 9 - 1, i / 3 % 3 - 1, i % 3 - 1]);
                let far = (near[0] - start[0]).abs() > REACH || (near[2] - start[2]).abs() > REACH;
                if !far && !seen.contains(&near) && is_crop(near) {
                    seen.insert(near);
                    found.push(near);
                }
            }
        }
        found.into_iter().map(|at| Crop::new(world, at)).collect()
    }

    /// What lies on the farm and belongs to this side, with what its soil work dug up.
    pub fn collect(self, farm: &mut Farm, world: &mut dyn World, way: Way) -> Vec<Held> {
        let dug = std::mem::take(farm.produce_of(way));
        let to_top = match self.kind {
            Kind::Arboreal => true,
            Kind::Cereal | Kind::Vegetable | Kind::Peat => false,
            // These hand their diggings on and look at nothing on the ground.
            _ => return dug,
        };
        let (low, mut high) = farm.reach();
        if to_top {
            high[1] = world.top();
        }
        for (id, stack) in world.loose(low, high) {
            let item = &stack.item_id;
            if (self.accepts_germling(world, item) || self.accepts_windfall(item))
                && world.pick_up(id)
            {
                farm.produce_of(way).push(stack);
            }
        }
        dug
    }
}

/// `FarmLogicOrchard.getHarvestBlocks`: fruit and field crops round a trunk or a field.
fn orchard(world: &dyn World, start: Pos) -> Vec<Crop> {
    let field = |at: Pos| {
        matches!(
            world.block(at).as_str(),
            "minecraft:wheat" | "minecraft:potatoes" | "minecraft:carrots"
        )
    };
    let fruit = |at: Pos| world.block(at) == "forestry:fruit_pod" && number(world, at, "age") >= 2;
    // Farmland and dirt are walked over where IndustrialCraft grows its crops.
    let walked = |at: Pos| {
        wood(world, at)
            || matches!(world.block(at).as_str(), FARMLAND | DIRT)
            || field(at)
            || fruit(at)
    };
    if !walked(start) {
        return Vec::new();
    }
    let mut crops = Vec::new();
    let mut take = |at: Pos| {
        if fruit(at) || (field(at) && ripe(world, at)) {
            crops.push(Crop {
                replant: true,
                ..Crop::new(world, at)
            });
        }
        crops.len()
    };
    take(start);
    let mut seen = HashSet::from([start]);
    let mut round = vec![start];
    while !round.is_empty() {
        let mut next = Vec::new();
        let mut taken = 0;
        for at in round {
            for i in 0..30 {
                let near = add(at, [i / 6 - 2, i / 3 % 2, i % 3 - 1]);
                let far = (near[0] - start[0]).abs() > 5 || (near[2] - start[2]).abs() > 5;
                if !far && !seen.contains(&near) && walked(near) {
                    seen.insert(near);
                    taken = take(near);
                    next.push(near);
                }
            }
        }
        round = if taken < 20 { next } else { Vec::new() };
    }
    crops
}

/// `FarmLogicCocoa.getHarvestBlocks`: the ripe pods round a trunk.
fn pods(world: &dyn World, start: Pos) -> Vec<Crop> {
    let pod = |at: Pos| world.block(at) == "minecraft:cocoa" && ripe(world, at);
    if !wood(world, start) && !pod(start) {
        return Vec::new();
    }
    let mut crops = Vec::new();
    if pod(start) {
        crops.push(Crop::new(world, start));
    }
    let mut seen = HashSet::from([start]);
    let mut round = vec![start];
    while !round.is_empty() && crops.len() < 20 {
        let mut next = Vec::new();
        for at in round {
            for i in 0..18 {
                let near = add(at, [i / 6 - 1, i / 3 % 2, i % 3 - 1]);
                let far = (near[0] - start[0]).abs() > 5 || (near[2] - start[2]).abs() > 5;
                if far || seen.contains(&near) {
                    continue;
                }
                if pod(near) {
                    crops.push(Crop::new(world, near));
                } else if !wood(world, near) {
                    continue;
                }
                seen.insert(near);
                next.push(near);
            }
        }
        round = next;
    }
    crops
}
