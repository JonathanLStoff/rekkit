use crate::world::Pos;

pub const TELEPOSER: &str = "blood_magic:teleposer";

const AIR: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
const PORTAL: &str = "minecraft:nether_portal";
const SPAWNER: &str = "minecraft:spawner";

pub fn focus_level(item: &str) -> Option<i32> {
    match item {
        "blood_magic:teleposition_focus" => Some(1),
        "blood_magic:enhanced_teleposition_focus" => Some(2),
        "blood_magic:reinforced_teleposition_focus" => Some(3),
        "blood_magic:demonic_teleposition_focus" => Some(4),
        _ => None,
    }
}

pub fn description(level: i32) -> &'static [&'static str] {
    match level {
        1 => &["An Enderpearl imbued with blood"],
        2 => &["A focus further enhanced in an altar"],
        3 => &["A stronger version of the focus,", "using a weak shard"],
        _ => &["A stronger version of the focus,", "using a demonic shard"],
    }
}

pub fn landing(taken: &[u32]) -> Option<u32> {
    (9..36).chain(0..9).find(|slot| !taken.contains(slot))
}

pub fn range(level: i32) -> i32 {
    level - 1
}

pub fn area(range: i32) -> impl Iterator<Item = [i32; 3]> {
    (0..=2 * range).flat_map(move |k| {
        (-range..=range).flat_map(move |i| (-range..=range).map(move |j| [i, k, j]))
    })
}

pub fn damage(here: Pos, there: Pos) -> i32 {
    let apart = |axis: usize| f64::from(here[axis]) - f64::from(there[axis]);
    let (dx, dy, dz) = (apart(0), apart(1) + 1.0, apart(2));
    (0.5 * (dx * dx + dy * dy + dz * dz).sqrt()) as i32
}

pub fn cube(level: i32) -> i32 {
    (2 * level - 1).pow(3)
}

pub fn price(damage: i32, pairs: i32, bodies: i32) -> i32 {
    damage.saturating_mul(pairs.saturating_add(bodies))
}

pub fn swappable(a: &str, b: &str, blacklist: &[String]) -> bool {
    if AIR.contains(&a) && AIR.contains(&b) {
        return false;
    }
    if listed(blacklist, a) || listed(blacklist, b) {
        return false;
    }
    a == SPAWNER || b == SPAWNER || (a != PORTAL && b != PORTAL)
}

fn listed(blacklist: &[String], id: &str) -> bool {
    blacklist.iter().any(|entry| {
        entry
            .trim()
            .strip_prefix(id)
            .is_some_and(|meta| meta.is_empty() || meta.starts_with(':'))
    })
}

pub fn search_box(at: Pos, range: i32, top: Option<f64>) -> ([f64; 3], [f64; 3]) {
    let [x, y, z] = at.map(f64::from);
    let d = f64::from(range);
    let max_y = match top {
        Some(top) => (y + 2.0 + 2.0 * d).min(top),
        None => y + 1.5 + 2.0 * d,
    };
    (
        [x - 0.5 - d, y + 0.5, z - 0.5 - d],
        [x + 0.5 + d, max_y, z + 0.5 + d],
    )
}

pub fn arrival(pos: [f64; 3], from: Pos, to: Pos) -> [f64; 3] {
    std::array::from_fn(|axis| pos[axis] - f64::from(from[axis]) + f64::from(to[axis]))
}
