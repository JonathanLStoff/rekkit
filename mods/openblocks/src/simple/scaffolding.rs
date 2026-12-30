//! The scaffolding (`BlockScaffolding`): it decays by itself.

/// Whether a tick takes a scaffolding down: one in `rate`, every one from a rate of 0 on. `roll`
/// draws a number from 0 to below the one it is given, and only when chance has a say.
pub fn decays(rate: i32, roll: impl FnOnce(i32) -> i32) -> bool {
    rate <= 0 || roll(rate) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_draw_in_the_rate_takes_it_down() {
        let gone = (0..4).filter(|&drawn| {
            decays(4, |rate| {
                assert_eq!(rate, 4);
                drawn
            })
        });
        assert_eq!(gone.collect::<Vec<_>>(), [0]);
    }

    #[test]
    fn a_rate_of_nothing_leaves_none_and_draws_nothing() {
        for rate in [0, -1, i32::MIN] {
            assert!(decays(rate, |_| panic!("drew")));
        }
    }
}
