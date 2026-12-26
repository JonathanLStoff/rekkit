//! Which way a machine faces when it is put down (`TileMachine.getFacing` and the
//! `onBlockPlaced` of the ones that do it their own way).

/// The horizontal sides, by the quarter turn of a player who looks there.
const SIDES: [&str; 4] = ["south", "west", "north", "east"];

/// The `facing` of `block`, just put at `pos` by a player whose feet are at `feet` and who looks
/// along `yaw`: the first of these the block can have.
pub fn facing(block: &str, pos: [i32; 3], feet: [f64; 3], yaw: f32) -> [&'static str; 2] {
    let look = ((yaw / 90.0).round() as i32).rem_euclid(4) as usize;
    let (away, toward) = (SIDES[look], SIDES[(look + 2) % 4]);
    // Standing on or under where it goes, near enough, turns it up or down.
    let near = |i: usize| (feet[i] - f64::from(pos[i])).abs() < 2.0;
    let eyes = feet[1] + 1.82 - f64::from(pos[1]);
    let steep = match (near(0) && near(2), eyes) {
        (true, e) if e > 2.0 => Some(("down", "up")),
        (true, e) if e < 0.0 => Some(("up", "down")),
        _ => None,
    };
    match block.strip_prefix("rustpower_2:").unwrap_or(block) {
        // It lies across the player, its outlet to the right.
        "pump" => [SIDES[(look + 3) % 4]; 2],
        // The 100 V side is the far one.
        "transformer" => [away; 2],
        // The pipe comes out at the far side.
        "grate" | "accelerator" => [steep.map_or(away, |s| s.0), away],
        _ => [steep.map_or(toward, |s| s.1), toward],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: [i32; 3] = [0, 64, 0];

    #[test]
    fn a_machine_looks_back_at_the_player() {
        let far = [0.5, 64.0, -3.0];
        assert_eq!(facing("rustpower_2:deployer", AT, far, 0.0)[0], "north");
        assert_eq!(facing("rustpower_2:deployer", AT, far, 90.0)[0], "east");
        assert_eq!(facing("rustpower_2:deployer", AT, far, -90.0)[0], "west");
        // Looking down at the ground beside one's feet changes nothing.
        let close = [0.5, 64.0, -0.6];
        assert_eq!(facing("rustpower_2:deployer", AT, close, 0.0)[0], "north");
    }

    #[test]
    fn one_above_or_below_turns_it() {
        let (above, below) = ([0.5, 65.0, 0.5], [0.5, 61.0, 0.5]);
        assert_eq!(facing("rustpower_2:deployer", AT, above, 0.0)[0], "up");
        assert_eq!(facing("rustpower_2:deployer", AT, below, 0.0)[0], "down");
        assert_eq!(facing("rustpower_2:grate", AT, above, 0.0)[0], "down");
        // A block that cannot takes the second.
        assert_eq!(facing("rustpower_2:cpu", AT, above, 0.0)[1], "north");
        let aside = [2.5, 65.0, 0.5];
        assert_eq!(facing("rustpower_2:deployer", AT, aside, 0.0)[0], "north");
    }

    #[test]
    fn some_go_their_own_way() {
        let far = [0.5, 64.0, -3.0];
        assert_eq!(facing("rustpower_2:grate", AT, far, 0.0), ["south"; 2]);
        assert_eq!(
            facing("rustpower_2:transformer", AT, far, 0.0),
            ["south"; 2]
        );
        // Intake to the left (east) of one who looks south.
        assert_eq!(facing("rustpower_2:pump", AT, far, 0.0), ["east"; 2]);
        assert_eq!(facing("rustpower_2:pump", AT, far, 180.0), ["west"; 2]);
    }
}
