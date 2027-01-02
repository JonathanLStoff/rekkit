use super::projectile::{FLYING, LANDED};
use super::seen;
use mod_api::*;

pub const WHITE: u32 = 0xFF_FFFF;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Planes {
    pub sprite: &'static str,

    pub half: f32,

    pub width: f32,

    pub cap: f32,
    pub scale: f32,

    pub yaw: f32,

    pub shake: f32,

    pub spin: f32,

    pub lies: Option<f32>,
}

impl Planes {
    const BOLT: Self = Self {
        sprite: "ferris_weaponry:entity/crossbow_bolt",
        half: 5.0,
        width: 0.5,
        cap: -4.0,
        scale: 0.05625,
        yaw: -90.0,
        shake: 4.0,
        spin: 0.0,
        lies: None,
    };
    const fn like_bolt(sprite: &'static str, half: f32, cap: f32) -> Self {
        Self {
            sprite,
            half,
            cap,
            ..Self::BOLT
        }
    }
    pub const fn bolt() -> Self {
        Self::BOLT
    }
    pub const fn dart() -> Self {
        Self::like_bolt("ferris_weaponry:entity/blowgun_dart", 4.0, -3.0)
    }

    pub const fn spear() -> Self {
        Self {
            width: 1.0,
            shake: 10.0,
            ..Self::like_bolt("ferris_weaponry:entity/spear", 14.0, -14.0)
        }
    }
    pub const fn knife() -> Self {
        Self {
            spin: -70.0,
            ..Self::like_bolt("ferris_weaponry:entity/knife", 8.0, -7.0)
        }
    }
    pub const fn dynamite() -> Self {
        Self {
            yaw: 90.0,
            shake: 0.0,
            spin: -50.0,
            lies: Some(180.0),
            ..Self::like_bolt("ferris_weaponry:entity/dynamite", 8.0, -7.0)
        }
    }
    pub const fn flail() -> Self {
        Self {
            scale: 0.15,
            shake: 0.0,
            ..Self::like_bolt("ferris_weaponry:entity/flail", 8.0, 1.5)
        }
    }

    pub fn draw(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
        tint: u32,
    ) {
        let values = seen::values(entity);
        let flying = matches!(values.get(FLYING), Some(Tag::Byte(1)));
        let pitch = if flying && self.spin != 0.0 {
            (self.spin * entity.age) % 360.0
        } else {
            self.lies.unwrap_or(entity.pitch)
        };
        let tremble = match values.get(LANDED) {
            Some(Tag::Long(landed)) => {
                let since = draw.game_time().saturating_sub(*landed) as f32 + entity.partial;
                let left = (self.shake - since).clamp(0.0, self.shake);
                -(left * 3.0).sin() * left
            }
            _ => 0.0,
        };
        let turn = |draw: &mut dyn BlockEntityDrawContext, axis, degrees| {
            draw.rotate_about(axis, degrees, [0.0; 3]);
        };
        draw.push();
        turn(draw, [0.0, 1.0, 0.0], entity.yaw + self.yaw);
        turn(draw, [0.0, 0.0, 1.0], pitch + tremble);
        turn(draw, [1.0, 0.0, 0.0], 45.0);
        draw.scale([self.scale; 3]);
        draw.translate([-4.0, 0.0, 0.0]);
        let cap = |y: f32, z: f32| [self.cap, y, z];
        let uv = [0.0, 2.5, 2.5, 5.0];
        for side in [2.0, -2.0] {
            let corners = [
                cap(-side, -2.0),
                cap(side, -2.0),
                cap(side, 2.0),
                cap(-side, 2.0),
            ];
            draw.quad(self.sprite, corners, uv, tint);
        }
        let long = self.half;
        for _ in 0..4 {
            turn(draw, [1.0, 0.0, 0.0], 90.0);

            let corners = [
                [-long, 2.0, 0.0],
                [-long, -2.0, 0.0],
                [long, -2.0, 0.0],
                [long, 2.0, 0.0],
            ];
            draw.quad(
                self.sprite,
                corners,
                [0.0, 2.5, 16.0 * self.width, 0.0],
                tint,
            );
        }
        draw.pop();
    }
}

impl EntityRenderer for Planes {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        self.draw(entity, draw, WHITE);
        Ok(())
    }
}
