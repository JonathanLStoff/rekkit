//! A flying player leans forward and lets arms and legs hang.

use mod_api::*;
use ox::glider::render::{lean, still_arm};

use super::render::seen;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn set_player_pose(event: &mut SetPlayerPoseEvent<'_>) {
    if !seen(event.player_ref.uuid()).is_some_and(|out| out.deployed) {
        return;
    }
    let mut root = PartPose::ZERO;
    [root.x_rot, root.y, root.z] = lean();
    let (walked, speed) = (event.player.walk_position, event.player.walk_speed);
    let mut done = event.pose.set_root(root);
    for (part, right) in [
        (HumanoidPart::RightArm, true),
        (HumanoidPart::LeftArm, false),
    ] {
        if let Some(mut arm) = event.pose.get(part) {
            arm.x_rot = still_arm(arm.x_rot, right, walked, speed);
            done = done.and(event.pose.set(part, arm));
        }
    }
    for part in [HumanoidPart::RightLeg, HumanoidPart::LeftLeg] {
        if let Some(mut leg) = event.pose.get(part) {
            leg.x_rot = 0.0;
            done = done.and(event.pose.set(part, leg));
        }
    }
    if let Err(error) = done {
        log::debug!("a player with a hang glider does not lean: {error:?}");
    }
}
