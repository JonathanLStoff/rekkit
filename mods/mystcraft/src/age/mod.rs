pub mod age_data;
pub mod builder;
pub mod modifiers;
pub mod spec;

pub use builder::AgeBuilder;
pub use spec::AgeSpec;

pub fn build(symbols: &[&str], seed: i64) -> AgeSpec {
    let mut builder = AgeBuilder::new(seed);
    for &id in symbols {
        if let Some(symbol) = crate::symbols::find(id) {
            builder.add_instability(symbol.instability);
            (symbol.apply)(&mut builder);
            builder.spec.symbols.push(id.to_string());
        }
    }
    crate::symbols::biomes::fill_controller(&mut builder);
    builder.finish()
}
