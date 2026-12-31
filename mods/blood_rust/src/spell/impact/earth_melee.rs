use super::earth_self::smash;
use super::{cells_between, centre, compass, Strike, AIR};
use crate::world::{Act, Cell, World};
use rekkit_core::inventory::ItemStack;

pub fn default(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = centre(strike, f64::from(3 * power + 2));
    let min = [x - potency, y - potency, z - potency];
    let max = [x + potency, y + potency, z + potency];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id != AIR && !cell.block_entity && cell.hardness != -1.0 {
            world.act(Act::Fling {
                pos,
                block: state_text(&cell),
            });
        }
    }
}

pub fn environmental(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = centre(strike, f64::from(3 * power + 2));
    let min = [x - potency, y - potency, z - potency];
    let max = [x + potency, y + potency, z + potency];
    for (pos, cell) in cells_between(world, min, max) {
        if cell.id == AIR || cell.block_entity {
            continue;
        }
        let Some(dust) = world.view.dust(&cell.id) else {
            continue;
        };
        world.act(Act::SpawnItem {
            stack: ItemStack::new(dust, 3),
            at: [f64::from(x), f64::from(y), f64::from(z)],
        });
        world.act(Act::Break { pos, drops: false });
    }
}

fn state_text(cell: &Cell) -> String {
    if cell.state.is_empty() {
        return cell.id.clone();
    }
    let properties: Vec<String> = cell
        .state
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{}[{}]", cell.id, properties.join(","))
}

pub fn offensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = centre(strike, f64::from(3 * power + 2));
    let min = [x - potency, y - potency, z - potency];
    let max = [x + potency, y + potency, z + potency];
    for (pos, cell) in cells_between(world, min, max) {
        if let Some(id) = smash(&cell.id) {
            world.set(pos, id);
        }
    }
}

pub fn defensive(strike: &Strike<'_>, world: &mut World<'_>) {
    let power = i32::from(strike.effect.levels.power);
    let potency = i32::from(strike.effect.levels.potency);
    let [x, y, z] = centre(strike, f64::from(3 * power + 2));
    let (dx, dz) = step(strike.look);
    let p = f64::from(potency);
    let vert = (2.0 + 0.5 * p * p + 0.5 * p) as i32;
    let horiz = potency + 1;
    for i in -horiz..=horiz {
        for j in 0..vert {
            let a = [x + i * dz, y + j, z + i * dx];
            let b = [x + i * dz, y + j - vert, z + i * dx];
            world.act(Act::Swap { a, b });
        }
    }
}

fn step(look: [f64; 3]) -> (i32, i32) {
    let [x, y, z] = look;
    let distance = (x * x + y * y + z * z).sqrt();
    if y.abs() > distance * 0.9 {
        (0, 0)
    } else {
        compass(look)
    }
}
