//! How each species' tree is built (`forestry.arboriculture.worldgen`).

use crate::genetics::{below, coin, unit};
use rekkit_core::util::XorShift64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    North,
    South,
    West,
    East,
}

/// The original's direction order; branches and random leans draw from it.
const SIDES: [Side; 4] = [Side::North, Side::South, Side::West, Side::East];

impl Side {
    fn step(self) -> [i32; 2] {
        match self {
            Side::North => [0, -1],
            Side::South => [0, 1],
            Side::West => [-1, 0],
            Side::East => [1, 0],
        }
    }

    fn axis(self) -> Axis {
        match self {
            Side::North | Side::South => Axis::Z,
            Side::West | Side::East => Axis::X,
        }
    }
}

/// What a shape writes to. Positions are relative to the sapling's (the square's north-west one).
pub trait Site {
    fn is_air(&self, at: [i32; 3]) -> bool;
    /// Air, or a block a tree grows through.
    fn is_open(&self, at: [i32; 3]) -> bool;
    fn log(&mut self, at: [i32; 3], axis: Axis);
    fn leaf(&mut self, at: [i32; 3]);
    /// A vine clinging to the block on its `side`.
    fn vine(&mut self, at: [i32; 3], side: Side);
    /// A fruit block on the trunk; the site rolls the chance.
    fn pod(&mut self, at: [i32; 3]);
}

/// The height a tree of this species will have here: its base and variance times the gene, 4 to 80.
pub fn height(species: &str, modifier: f32, rng: &mut XorShift64) -> i32 {
    let tree = find(species);
    let base = tree.base + below(rng, tree.vary);
    round(base as f32 * modifier).clamp(4, 80)
}

/// Builds the tree. `species` is the uid ("treeOak", "treeAcaciaVanilla"; unknown = oak). `pods` = its species bears fruit blocks.
pub fn build(
    species: &str,
    site: &mut dyn Site,
    rng: &mut XorShift64,
    height: i32,
    girth: i32,
    height_modifier: f32,
    pods: bool,
) {
    // Several shapes divide by the height.
    if height <= 0 {
        return;
    }
    let mut builder = Builder {
        site,
        rng,
        height,
        girth: girth.max(1),
        height_modifier,
        pods,
    };
    (find(species).grow)(&mut builder);
}

struct Species {
    uid: &'static str,
    base: i32,
    vary: i32,
    grow: fn(&mut Builder),
}

const fn tree(uid: &'static str, base: i32, vary: i32, grow: fn(&mut Builder)) -> Species {
    Species {
        uid,
        base,
        vary,
        grow,
    }
}

/// Oak is first: it is the fallback. "Sequioa" and "Mahogony" are the original's spellings.
const TREES: [Species; 35] = [
    tree("treeOak", 5, 2, oak),
    tree("treeDarkOak", 5, 2, oak),
    tree("treeBirch", 5, 2, oak),
    tree("treeAcaciaVanilla", 5, 2, oak),
    tree("treePoplar", 8, 3, poplar),
    tree("treeDate", 6, 2, date),
    tree("treeLarch", 6, 5, larch),
    tree("treeBalsa", 6, 6, balsa),
    tree("treeLemon", 6, 3, lemon),
    tree("treePlum", 6, 3, lemon),
    tree("treePapaya", 7, 2, papaya),
    tree("treeSipiri", 10, 8, greenheart),
    tree("treeEbony", 10, 4, ebony),
    tree("treeBaobab", 6, 6, baobab),
    tree("treeCherry", 4, 4, cherry),
    tree("treeSpruce", 5, 3, spruce),
    tree("treeChestnut", 7, 3, chestnut),
    tree("treeLime", 6, 4, lime),
    tree("treeTeak", 6, 3, teak),
    tree("treeWalnut", 7, 3, walnut),
    tree("treeWenge", 6, 2, wenge),
    tree("treeCocobolo", 8, 8, cocobolo),
    tree("treeKapok", 10, 8, kapok),
    tree("treeWillow", 5, 2, willow),
    tree("treeMahogony", 12, 6, mahogany),
    tree("treeZebrawood", 8, 8, zebrawood),
    tree("treeSequioa", 20, 5, sequoia),
    tree("treeGigant", 35, 15, sequoia),
    tree("treeJungle", 5, 2, jungle),
    tree("treeMaple", 7, 5, maple),
    tree("treePine", 6, 4, pine),
    tree("treeIpe", 6, 4, ipe),
    tree("treeAcacia", 5, 2, acacia),
    tree("treePadauk", 6, 6, padauk),
    tree("treeMahoe", 6, 3, mahoe),
];

fn find(uid: &str) -> &'static Species {
    TREES.iter().find(|t| t.uid == uid).unwrap_or(&TREES[0])
}

/// `Math.round`.
fn round(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}

/// The cells a shape of this radius visits along one axis; the start truncates toward zero.
fn span(centre: f32, radius: f32) -> std::ops::Range<i32> {
    let start = (centre - radius) as i32;
    start..start + (radius * 2.0 + 1.0).ceil() as i32
}

/// Where a leaf or wood block may go.
#[derive(Clone, Copy)]
enum Mode {
    /// Only into air.
    Air,
    /// Air or anything a tree grows through.
    Soft,
    All,
}

#[derive(Clone, Copy)]
struct Branch {
    spread_y: f32,
    spread_xz: f32,
    radius: i32,
    count: i32,
    chance: f32,
}

fn limb(spread_y: f32, spread_xz: f32, radius: i32, count: i32, chance: f32) -> Branch {
    Branch {
        spread_y,
        spread_xz,
        radius,
        count,
        chance,
    }
}

#[derive(Clone, Copy)]
struct Ring {
    radius: f32,
    width: i32,
    layers: i32,
    chance: f32,
    mode: Mode,
}

struct Builder<'a> {
    site: &'a mut dyn Site,
    rng: &'a mut XorShift64,
    height: i32,
    girth: i32,
    height_modifier: f32,
    pods: bool,
}

impl Builder<'_> {
    fn allows(&self, at: [i32; 3], mode: Mode) -> bool {
        match mode {
            Mode::Air => self.site.is_air(at),
            Mode::Soft => self.site.is_open(at),
            Mode::All => true,
        }
    }

    fn log(&mut self, at: [i32; 3], axis: Axis, mode: Mode) -> bool {
        let ok = self.allows(at, mode);
        if ok {
            self.site.log(at, axis);
        }
        ok
    }

    fn leaf(&mut self, at: [i32; 3], mode: Mode) {
        if self.allows(at, mode) {
            self.site.leaf(at);
        }
    }

    /// An even trunk has its middle between two blocks.
    fn centred(&self, [x, y, z]: [i32; 3]) -> [f32; 3] {
        let shift = if self.girth % 2 == 0 { 0.5 } else { 0.0 };
        [x as f32 + shift, y as f32, z as f32 + shift]
    }

    /// A flat leaf disc; like every disc of the original it is `girth` wider than asked.
    fn disc(&mut self, at: [i32; 3], radius: f32, layers: i32, mode: Mode) {
        let [cx, _, cz] = self.centred(at);
        let radius = radius + self.girth as f32;
        for x in span(cx, radius) {
            for z in span(cz, radius) {
                if (x as f32 - cx).hypot(z as f32 - cz) <= radius + 0.01 {
                    for y in at[1]..at[1] + layers {
                        self.leaf([x, y, z], mode);
                    }
                }
            }
        }
    }

    /// One-layer soft discs from `top` downwards; returns the next free level.
    fn discs(&mut self, top: i32, radii: &[f32]) -> i32 {
        let mut y = top;
        for &radius in radii {
            self.disc([0, y, 0], radius, 1, Mode::Soft);
            y -= 1;
        }
        y
    }

    /// A disc around every block of the branches.
    fn crowns(&mut self, ends: &[[i32; 3]], lift: i32, radius: f32, layers: i32) {
        for &[x, y, z] in ends {
            self.disc([x, y + lift, z], radius, layers, Mode::Air);
        }
    }

    fn ring(&mut self, [cx, cy, cz]: [f32; 3], ring: Ring) {
        let inner = ring.radius - ring.width as f32 - 0.01;
        for x in span(cx, ring.radius) {
            for y in cy as i32..cy as i32 + ring.layers {
                for z in span(cz, ring.radius) {
                    if unit(self.rng) > ring.chance {
                        continue;
                    }
                    let distance = (x as f32 - cx).hypot(z as f32 - cz);
                    if inner < distance && distance <= ring.radius + 0.01 {
                        self.leaf([x, y, z], ring.mode);
                    }
                }
            }
        }
    }

    fn sphere(&mut self, [cx, cy, cz]: [f32; 3], radius: i32) {
        let r = radius as f32;
        for x in span(cx, r) {
            for y in span(cy, r) {
                for z in span(cz, r) {
                    let [dx, dy, dz] = [x as f32 - cx, y as f32 - cy, z as f32 - cz];
                    if (dx * dx + dy * dy + dz * dz).sqrt() <= r + 0.01 {
                        self.leaf([x, y, z], Mode::Air);
                    }
                }
            }
        }
    }

    /// A round slab of wood, not widened by the girth.
    fn slab(&mut self, y: i32, radius: i32) {
        let r = radius as f32;
        for x in span(0.0, r) {
            for z in span(0.0, r) {
                if (x as f32).hypot(z as f32) <= r + 0.01 {
                    // Ties go to east-west, as the original's facing test.
                    let axis = if x.abs() >= z.abs() { Axis::X } else { Axis::Z };
                    self.log([x, y, z], axis, Mode::Soft);
                }
            }
        }
    }

    /// The straight or leaning trunk, its vines and pods; returns the top blocks.
    fn trunk(
        &mut self,
        height: i32,
        girth: i32,
        vines: f32,
        lean: Option<(Side, f32)>,
    ) -> Vec<[i32; 3]> {
        let mut tops = Vec::new();
        let lean_from = (height as f32 * 0.33).floor() as i32;
        let off = (girth - 1) / 2;
        // Carried from column to column, as in the original.
        let mut previous = [0, 0];
        for x in 0..girth {
            for z in 0..girth {
                for y in 0..height {
                    let ([dx, dz], amount, axis) = match lean {
                        Some((side, amount)) => (side.step(), amount, side.axis()),
                        None => ([0, 0], 0.0, Axis::Y),
                    };
                    let slant = if y < lean_from {
                        0.0
                    } else {
                        amount * (y - lean_from) as f32 / (height - lean_from) as f32
                    };
                    let shift = [dx, dz].map(|d| (d as f32 * slant - off as f32).floor() as i32);
                    let at = [x + shift[0], y, z + shift[1]];
                    if shift != previous {
                        previous = shift;
                        if y > 0 {
                            self.log([at[0], y - 1, at[2]], axis, Mode::All);
                        }
                    }
                    self.log(at, Axis::Y, Mode::All);
                    self.vines(at, vines);
                    if y + 1 == height {
                        tops.push(at);
                    }
                }
            }
        }
        if self.pods {
            self.pods(height, girth);
        }
        tops
    }

    /// The usual trunk: full height and girth, no vines, no lean.
    fn stem(&mut self) -> Vec<[i32; 3]> {
        self.trunk(self.height, self.girth, 0.0, None)
    }

    fn vines(&mut self, [x, y, z]: [i32; 3], chance: f32) {
        if chance <= 0.0 {
            return;
        }
        // Each vine names the side the trunk is on.
        for (at, side) in [
            ([x - 1, y, z], Side::East),
            ([x + 1, y, z], Side::West),
            ([x, y, z - 1], Side::South),
            ([x, y, z + 1], Side::North),
        ] {
            if unit(self.rng) < chance && self.site.is_air(at) {
                self.site.vine(at, side);
            }
        }
    }

    fn pods(&mut self, height: i32, girth: i32) {
        for y in 3..height {
            for x in 0..girth {
                // Only the first row and column, and not shifted like a wide trunk: the original's test.
                for z in (0..girth).filter(|&z| x == 0 || z == 0) {
                    for at in [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]] {
                        if self.site.is_open(at) {
                            self.site.pod(at);
                        }
                    }
                }
            }
        }
    }

    /// Buttress stubs around the foot.
    fn buttresses(&mut self, chance: f32, max_height: f32) {
        let off = (self.girth + 1) / 2;
        let max = self.girth / 2 + off + i32::from(self.girth % 2 == 0);
        for x in -off..max {
            for z in -off..max {
                // The original means to skip four corners; only this one is inside the range.
                if x == -off && z == -off {
                    continue;
                }
                let stub = below(self.rng, round(self.height as f32 * max_height));
                if unit(self.rng) < chance {
                    for y in 0..stub {
                        self.log([x, y, z], Axis::Y, Mode::Soft);
                    }
                }
            }
        }
    }

    /// Branches to all four sides. Returns every block placed, not only the tips.
    fn branches(&mut self, y: i32, [x, z]: [i32; 2], branch: Branch) -> Vec<[i32; 3]> {
        let mut placed = Vec::new();
        for side in SIDES {
            let [dx, dz] = side.step();
            // A rising step keeps whatever facing the last step had.
            let mut axis = side.axis();
            for _ in 0..branch.count {
                if unit(self.rng) > branch.chance {
                    continue;
                }
                let mut at = [x, y, z];
                for _ in 0..branch.radius.max(1) {
                    if unit(self.rng) < branch.spread_y {
                        at[1] += 1;
                    } else if unit(self.rng) < branch.spread_xz {
                        let jitter = if coin(self.rng) { 1 } else { -1 };
                        if dx == 0 {
                            at[0] += jitter;
                            axis = Axis::X;
                        } else {
                            at[2] += jitter;
                            axis = Axis::Z;
                        }
                    } else {
                        at[0] += dx;
                        at[2] += dz;
                        axis = side.axis();
                    }
                    if !self.log(at, axis, Mode::Soft) {
                        break;
                    }
                    placed.push(at);
                }
            }
        }
        placed
    }

    /// Branches from the middle, each block of them wrapped in a leaf ring.
    fn ringed(&mut self, y: i32, branch: Branch, ring: Ring) {
        for end in self.branches(y, [0, 0], branch) {
            let centre = self.centred(end);
            self.ring(centre, ring);
        }
    }

    /// A level for a high leaf ball, leaning to the upper half.
    fn upper_half(&mut self, level: i32) -> i32 {
        if coin(self.rng) && level < self.height / 2 {
            self.height / 2 + below(self.rng, self.height / 2)
        } else {
            level
        }
    }

    fn jittered(&mut self, y: i32, from: i32, range: i32) -> [f32; 3] {
        let x = from + below(self.rng, range);
        let z = from + below(self.rng, range);
        [x as f32, y as f32, z as f32]
    }

    /// Small leaf balls from level 10 up, one for every four levels.
    fn high_balls(&mut self) {
        for _ in 0..self.height / 4 {
            let level = 10 + below(self.rng, self.height - 10);
            let level = self.upper_half(level);
            let centre = self.jittered(level, -1, 3);
            self.sphere(centre, 1);
        }
    }
}

fn oak(b: &mut Builder) {
    b.stem();
    let h = b.height;
    for (y, radius) in [(h + 1, 0.0), (h, 0.5), (h - 1, 1.9), (h - 2, 1.9)] {
        b.disc([0, y, 0], radius, 1, Mode::Air);
    }
}

fn poplar(b: &mut Builder) {
    b.stem();
    let radius = (b.girth - 1) as f32 / 2.0;
    for y in (b.girth..=b.height + 1).rev() {
        b.discs(y, &[radius]);
    }
}

fn date(b: &mut Builder) {
    b.stem();
    let m = b.height as f32 / 6.0;
    b.discs(b.height + 1, &[m * 2.0, m * 0.5, 0.0]);
}

fn larch(b: &mut Builder) {
    b.stem();
    let m = (b.height / 8).max(1) as f32;
    let mut y = b.discs(b.height + 1, &[0.0, m]);
    while y > 2 {
        y = b.discs(y, &[2.0 * m, m]);
    }
}

fn balsa(b: &mut Builder) {
    b.stem();
    let radius = (b.girth - 1) as f32 / 2.0;
    b.leaf([0, b.height, 0], Mode::Air);
    let mut y = b.discs(b.height - 1, &[radius]);
    if b.height > 10 {
        y = b.discs(y, &[radius]);
    }
    // One bare level, then leaves down to 7.
    for y in (7..y).rev() {
        b.discs(y, &[radius]);
    }
}

fn lemon(b: &mut Builder) {
    b.stem();
    let level = b.height - b.girth;
    let level = if level > 2 { level } else { 3 };
    let radius = round((2 + below(b.rng, b.girth)) as f32 * (b.height as f32 / 4.0)).min(4);
    b.sphere(b.centred([0, level, 0]), radius);
}

fn papaya(b: &mut Builder) {
    b.stem();
    let ends = b.branches(b.height, [0, 0], limb(0.15, 0.25, b.height / 4, 1, 0.25));
    b.crowns(&ends, 0, 1.0, 1);
    let level = b.height - b.girth;
    let level = if level > 3 { level } else { 4 };
    let radius = round((2 + below(b.rng, b.girth)) as f32 * (b.height as f32 / 8.0));
    b.sphere(b.centred([0, level, 0]), radius);
}

fn greenheart(b: &mut Builder) {
    b.trunk(b.height, b.girth, 0.4, None);
    b.buttresses(0.5, 0.2);
    let mut y = b.discs(b.height + 1, &[0.0, 0.5, 1.5]);
    while y > b.height - 4 {
        y = b.discs(y, &[1.9]);
    }
    b.discs(y, &[1.5, 0.5]);
    b.high_balls();
}

fn ebony(b: &mut Builder) {
    let (h, g) = (b.height, b.girth);
    let off = (g - 1) / 2;
    // Integer division in the original: tall ones never break off.
    let snap = 0.1 * (10 / h) as f32;
    let mut columns = 0;
    for x in -off..g - off {
        for z in -off..g - off {
            // The original clears the sapling from a skipped cell; the site has already removed it.
            if unit(b.rng) >= 0.6 {
                continue;
            }
            for y in 0..h {
                b.log([x, y, z], Axis::Y, Mode::All);
                if y > h / 2 && unit(b.rng) < snap {
                    break;
                }
            }
            columns += 1;
        }
    }
    if columns == 0 {
        b.trunk(h, 1, 0.6, None);
    }
    for _ in 0..2 * h {
        let level = 2 * g + below(b.rng, h - g);
        let level = b.upper_half(level);
        let centre = b.jittered(level, -g, 2 * g);
        let radius = 1 + below(b.rng, g);
        b.sphere(centre, radius);
    }
}

fn baobab(b: &mut Builder) {
    let (h, g) = (b.height, b.girth);
    b.trunk(h - 1, g, 0.0, None);
    // Branches start two above the trunk: without a wood slab they float, as in the original.
    let ends = b.branches(h, [0, 0], limb(0.0, 0.5, 4, 6, 1.0));
    b.crowns(&ends, 0, 0.0, 2);
    if unit(b.rng) < 0.3 {
        b.slab(h - 1, g);
    } else if coin(b.rng) {
        b.slab(h - 1, g - 1);
    }
    b.discs(h + 1, &[2.0, 1.5, 1.0]);
    for _ in 0..h / 2 {
        let level = h - 1 + below(b.rng, 4);
        let level = b.upper_half(level);
        let centre = b.jittered(level, -g, 2 * g);
        let radius = 1 + if g > 1 { below(b.rng, g - 1) } else { 0 };
        b.sphere(centre, radius);
    }
    for _ in 0..h / 4 {
        let low = round(6.0 * b.height_modifier).clamp(0, h);
        let level = low + if low < h { below(b.rng, h - low) } else { 0 };
        let level = b.upper_half(level);
        let centre = b.jittered(level, -1, 3);
        let radius = 1 + below(b.rng, 2);
        b.sphere(centre, radius);
    }
}

fn leaf_ring(radius: f32, width: i32, mode: Mode) -> Ring {
    Ring {
        radius,
        width,
        layers: 2,
        chance: 1.0,
        mode,
    }
}

fn cherry(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 1.0]);
    let mut reach = b.height / 2;
    while y > 2 {
        let ring = leaf_ring(reach.min(4) as f32, 3, Mode::Air);
        b.ringed(y, limb(0.2, 0.5, reach, 1, 1.0), ring);
        y -= 2;
        reach += 1;
    }
}

fn spruce(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 1.0]);
    let mut reach = b.height / 4;
    while y > 2 {
        let ring = leaf_ring(reach.min(4) as f32, 3, Mode::Soft);
        b.ringed(y, limb(0.2, 0.5, reach, 1, 1.0), ring);
        y = b.discs(y, &[2.0, 1.0]);
        reach += 1;
    }
}

fn chestnut(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 0.5]);
    while y > 4 {
        y = b.discs(y, &[2.0]);
        if coin(b.rng) {
            y = b.discs(y, &[2.0]);
        }
        let ends = b.branches(y, [0, 0], limb(0.5, 0.5, b.height / 2, 2, 1.0));
        b.crowns(&ends, 0, 1.0, 2);
        // Does not use up the level.
        b.discs(y, &[1.5]);
    }
}

fn lime(b: &mut Builder) {
    b.stem();
    let reach = round(b.height as f32 * 0.25);
    let ends = b.branches(3, [0, 0], limb(0.25, 0.1, reach, 2, 0.5));
    b.crowns(&ends, 0, 0.0, 1);
    b.discs(b.height + 1, &[0.0]);
    let mut radius = 1.0;
    for y in (2..=b.height).rev() {
        b.discs(y, &[radius]);
        radius += 0.25;
    }
}

fn teak(b: &mut Builder) {
    b.stem();
    let m = (b.height as f32 / 6.0).min(2.0);
    let ring = leaf_ring(2.0, round(3.0 * m), Mode::Air);
    b.ringed(b.height - 3, limb(0.2, 0.5, b.height / 3, 1, 1.0), ring);
    let mut y = b.discs(b.height + 1, &[0.0, 0.5 * m, 1.9 * m, 1.9 * m]);
    if coin(b.rng) {
        y = b.discs(y, &[1.9 * m]);
    }
    b.discs(y, &[0.5 * m]);
}

fn walnut(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 0.5, 1.5, 2.0]);
    let mut reach = 2.0_f32;
    while y >= 3 {
        let ring = leaf_ring((reach as i32).min(4) as f32, 2, Mode::Soft);
        b.ringed(y, limb(0.2, 0.2, reach as i32, 1, 0.5), ring);
        y -= 1;
        reach += 0.25;
    }
}

fn wenge(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 0.5, 1.5, 2.0]);
    let mut reach = 3.0_f32;
    while y > 1 {
        y = b.discs(y, &[3.0]);
        let ring = leaf_ring(3.0, 3, Mode::Soft);
        b.ringed(y, limb(0.2, 0.2, reach as i32, 2, 0.75), ring);
        y -= 1;
        reach += 0.5;
    }
}

fn cocobolo(b: &mut Builder) {
    for [x, y, z] in b.stem() {
        b.leaf([x, y + 1, z], Mode::Air);
    }
    let mut y = b.discs(b.height - 1, &[1.0]);
    if b.height > 10 {
        y = b.discs(y, &[2.0]);
    }
    y = b.discs(y, &[0.0]);
    while y > 4 {
        let off = if coin(b.rng) { -1 } else { 1 };
        let radius = if y % 2 == 0 { 2.0 } else { 0.0 };
        b.disc([off, y, off], radius, 1, Mode::Air);
        y -= 1;
    }
}

fn kapok(b: &mut Builder) {
    b.trunk(b.height, b.girth, 0.6, None);
    b.buttresses(0.8, 0.4);
    let y = b.discs(b.height + 1, &[0.0, 0.5, 1.9]);
    let reach = round((b.girth * (b.height - y)) as f32 / 1.5) + 6;
    let ends = b.branches(y, [0, 0], limb(0.3, 0.25, reach, 6, 1.0));
    b.crowns(&ends, 1, 2.0, 2);
    b.high_balls();
}

fn willow(b: &mut Builder) {
    b.trunk(b.height, b.girth, 0.8, None);
    b.buttresses(0.2, 0.2);
    let mut y = b.discs(b.height + 1, &[0.0, 1.5, 2.5, 3.0, 3.0]);
    // The curtain is not centred on wide trunks.
    let curtain = |width, chance| Ring {
        radius: 4.0,
        width,
        layers: 1,
        chance,
        mode: Mode::Air,
    };
    while y > 2 {
        if (y - 3) % 6 == 0 {
            b.branches(y, [0, 0], limb(0.0, 0.0, 2, 1, 1.0));
        }
        b.ring([0.0, y as f32, 0.0], curtain(2, 1.0));
        y -= 1;
    }
    for (below_y, chance) in [(0, 1.0), (1, 1.0), (2, 0.4)] {
        b.ring([0.0, (y - below_y) as f32, 0.0], curtain(1, chance));
    }
}

fn mahogany(b: &mut Builder) {
    b.trunk(b.height, b.girth, 0.6, None);
    b.buttresses(0.4, 0.4);
    let mut ends = Vec::new();
    for y in b.height - 4..b.height - 2 {
        let reach = round((b.height - y) as f32 * 0.5);
        ends.extend(b.branches(y, [0, 0], limb(0.15, 0.25, reach, 1, 0.25)));
    }
    b.crowns(&ends, 0, 2.0, 2);
    b.discs(b.height + 1, &[0.0, 1.5, 2.0, 3.0, 3.0, 2.0]);
}

fn zebrawood(b: &mut Builder) {
    b.stem();
    b.buttresses(0.8, 0.3);
    let ends = b.branches(b.height - 4, [0, 0], limb(0.0, 0.25, 3, 2, 0.75));
    b.crowns(&ends, 0, 1.0, 2);
    let mut y = b.discs(b.height + 1, &[0.0, 0.5, 1.9]);
    while y > b.height - 4 {
        y = b.discs(y, &[2.5]);
    }
    b.discs(y, &[1.9]);
    b.high_balls();
}

fn sequoia(b: &mut Builder) {
    b.stem();
    b.buttresses(0.4, 0.4);
    let top = b.height / 3 + below(b.rng, b.height / 6);
    let mut ends = Vec::new();
    for y in top..b.height {
        let reach = ((b.height - y) / 2).min(4);
        ends.extend(b.branches(y, [0, 0], limb(0.05, 0.25, reach, 1, 0.5)));
    }
    b.crowns(&ends, 0, 1.0, 1);
    let mut y = b.discs(b.height + 2, &[0.0, 1.0, 1.0]);
    while y > top {
        y = b.discs(y, &[1.0]);
    }
    b.discs(y, &[0.0]);
}

fn jungle(b: &mut Builder) {
    let mut vines = 0.0;
    if b.girth >= 2 {
        // Past the 80 clamp on purpose.
        b.height = (b.height as f32 * 1.5) as i32;
        vines = 0.8;
    }
    b.trunk(b.height, b.girth, vines, None);
    if b.height > 10 {
        let mut ends = Vec::new();
        let mut y = 6;
        while y < b.height - 2 {
            ends.extend(b.branches(y, [0, 0], limb(0.5, 0.0, 2, 1, 0.25)));
            // May repeat a level.
            y += below(b.rng, 4);
        }
        b.crowns(&ends, 0, 0.0, 1);
    }
    let m = b.height as f32 / 7.0;
    b.discs(b.height + 1, &[0.0, 0.5 * m, 1.9 * m, 1.9 * m]);
}

/// Short branches all the way up, from level 2 to `below_top` under the top.
fn whorls(b: &mut Builder, below_top: i32, spread: (f32, f32), reach: f32) -> Vec<[i32; 3]> {
    let mut ends = Vec::new();
    for y in 2..b.height - below_top {
        let radius = round((b.height - y) as f32 * reach);
        ends.extend(b.branches(y, [0, 0], limb(spread.0, spread.1, radius, 1, 0.25)));
    }
    ends
}

/// The stepped cone of maple and pine.
fn cone(b: &mut Builder, slope: f32) {
    let step = slope / b.height as f32;
    let mut y = b.discs(b.height + 1, &[0.0, 1.0]);
    let mut k = 2.0;
    while y > 1 {
        y = b.discs(y, &[3.0 * step * k, 2.0 * step * k]);
        k += 2.0;
    }
}

fn maple(b: &mut Builder) {
    b.stem();
    let ends = whorls(b, 2, (0.15, 0.25), 0.25);
    b.crowns(&ends, 0, 2.0, 2);
    cone(b, 1.0);
}

fn pine(b: &mut Builder) {
    b.stem();
    let ends = whorls(b, 2, (0.05, 0.1), 0.25);
    b.crowns(&ends, 0, 2.0, 1);
    cone(b, 1.25);
}

fn ipe(b: &mut Builder) {
    b.stem();
    let wide = b.girth as f32 * 0.65;
    let mut y = b.discs(b.height + 1, &[0.0, 0.2 * wide, 0.2 * wide]);
    let mut ends = Vec::new();
    while y > 2 {
        let reach = round(wide * (b.height - y) as f32 / 1.5);
        ends.extend(b.branches(y, [0, 0], limb(0.25, 0.25, reach, 2, 1.0)));
        y -= 2;
    }
    b.crowns(&ends, 0, 2.0, 2);
}

fn acacia(b: &mut Builder) {
    let first = SIDES[below(b.rng, 4) as usize];
    let amount = b.height as f32 / 4.0;
    let mut tops = b.trunk(b.height, b.girth, 0.0, Some((first, amount)));
    if b.height > 5 && coin(b.rng) {
        let others: Vec<Side> = SIDES.into_iter().filter(|&s| s != first).collect();
        let second = others[below(b.rng, 3) as usize];
        let short = round(b.height as f32 * 0.66);
        tops.extend(b.trunk(short, b.girth, 0.0, Some((second, amount))));
    }
    let h = b.height as f32;
    let spread = |y: i32| (1.5 * h - y as f32 + 2.0) / 4.0;
    let thick = |y: i32| round(y as f32 / 10.0).max(1);
    let mut ends = Vec::new();
    for [x, top, z] in tops {
        let y = top + 1;
        b.disc([x, y, z], spread(y), 1, Mode::Air);
        let width = if coin(b.rng) { 3.0 } else { 2.5 };
        let reach = round(spread(y) * width - 4.0);
        ends.extend(b.branches(y - 1 - thick(y), [x, z], limb(0.0, 0.1, reach, 2, 1.0)));
    }
    for [x, y, z] in ends {
        let width = if coin(b.rng) { 1.0 } else { 1.5 };
        let layers = thick(y);
        b.disc([x, y - layers + 1, z], spread(y) * width, layers, Mode::Air);
    }
}

fn padauk(b: &mut Builder) {
    b.stem();
    let mut y = b.discs(b.height + 1, &[0.0, 1.5, 3.0]);
    let wanted = below(b.rng, 3) + 1;
    let mut done = 0;
    while y > 3 && done < wanted {
        y = b.discs(y, &[4.5]);
        done += 1;
        // Stray limbs under every wide layer. The original draws them from an unseeded Random.
        for _ in 0..b.girth * 4 {
            if !coin(b.rng) {
                continue;
            }
            let side = if coin(b.rng) { 1 } else { -1 };
            let length = below(b.rng, 4);
            let north = coin(b.rng);
            let mut level = y;
            for j in 1..=length {
                if j == length && coin(b.rng) {
                    level += 1;
                }
                if north {
                    b.log([0, level, j * side], Axis::Z, Mode::All);
                } else {
                    b.log([j * side, level, 0], Axis::X, Mode::All);
                }
            }
        }
    }
}

fn mahoe(b: &mut Builder) {
    b.stem();
    let ends = whorls(b, 1, (0.15, 0.25), 0.75);
    b.crowns(&ends, 0, 2.0, 2);
    let level = b.height - b.girth;
    let level = if level > 3 { level } else { 4 };
    let radius = 3 + below(b.rng, b.girth);
    b.sphere(b.centred([0, level, 0]), radius);
}
