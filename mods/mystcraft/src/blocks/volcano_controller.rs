pub const BLOCK: &str = "mystcraft:volcanocontroller";
pub const LIGHT: u8 = 15;
pub const HARDNESS: f32 = 1.0;
pub const PIPE_TOP_KEY: &str = "PipeTop";

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controller {
    pub pipe_top: i32,
}
