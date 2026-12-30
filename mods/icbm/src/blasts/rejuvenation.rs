use super::{Act, Blast, Flow, Pos, World};

#[derive(Debug, Default)]
pub struct Rejuvenation;

impl Rejuvenation {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Blast for Rejuvenation {
    fn step(&mut self, w: &mut World<'_>, _call: i32) -> Flow {
        let pos: Pos = w.center.map(|k| k.floor() as i32);
        w.acts.push(Act::Regenerate { pos });
        Flow::Done
    }
}
