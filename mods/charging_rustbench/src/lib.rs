pub mod bench;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bench {
    Mk1,
    Mk2,
    Mk3,
}

pub const BENCHES: [(&str, Bench); 3] = [
    ("charging_bench_mk1", Bench::Mk1),
    ("charging_bench_mk2", Bench::Mk2),
    ("charging_bench_mk3", Bench::Mk3),
];

impl Bench {
    pub fn from_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("charging_rustbench:")?;
        BENCHES
            .iter()
            .find(|(id, _)| *id == name)
            .map(|(_, bench)| *bench)
    }
}
