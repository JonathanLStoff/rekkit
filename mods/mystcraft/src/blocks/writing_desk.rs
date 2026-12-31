pub const HARDNESS: f32 = 2.5;

pub fn other_half(pos: [i32; 3], facing: [i32; 3]) -> [i32; 3] {
    [pos[0] + facing[0], pos[1] + facing[1], pos[2] + facing[2]]
}
