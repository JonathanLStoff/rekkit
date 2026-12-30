pub mod bazooka;
pub mod blaster;
pub mod chain;
pub mod cost;
pub mod crystal;
pub mod effect;
pub mod impact;
pub mod paradigm;
pub mod projectile;
pub mod simple;
pub mod table;
pub mod tool;

fn block_of(at: [f64; 3]) -> [i32; 3] {
    [at[0] as i32, at[1].floor() as i32, at[2] as i32]
}
