//! The variometer (`Vario`): whether it sounds, how loud, and which tone a climb or a sink has.
//! One for each client, as in the original.

use super::beeper::Beeper;
use super::flight::{Window, SINK_MOST};

/// The fastest climb it tells apart.
const CLIMB_MOST: f64 = 0.4;
const LOUDER_BY: i16 = 2;
const QUIETEST: i16 = 2;
const LOUDEST: i16 = 20;
/// Steps of 50 ms without a word from the glider after which it falls silent.
const MISSED_MOST: u8 = 11;

/// What the beeper is to sound: a tone, and how fast it beeps. A rate of 0 is one long tone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub frequency: f64,
    pub beeps: f64,
}

/// The tone of an average vertical speed.
pub fn tone(vertical: f64) -> Tone {
    if vertical <= 0.0 {
        let part = (vertical.max(SINK_MOST) - SINK_MOST) / SINK_MOST.abs();
        Tone {
            frequency: part * 300.0 + 300.0,
            beeps: 0.0,
        }
    } else {
        let part = vertical.min(CLIMB_MOST) / CLIMB_MOST;
        Tone {
            frequency: part * 1400.0 + 600.0,
            beeps: part * 20.0 + 4.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vario {
    on: bool,
    volume: i16,
    window: Window,
    /// The steps since the glider was last heard of; None while there is none.
    missed: Option<u8>,
    beeper: Beeper,
}

impl Default for Vario {
    fn default() -> Self {
        Self::new()
    }
}

impl Vario {
    pub const fn new() -> Self {
        let volume = 8;
        Self {
            on: false,
            volume,
            window: Window::new(),
            missed: None,
            beeper: Beeper::new(volume << 8),
        }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Of 2 to 20.
    pub fn volume(&self) -> i16 {
        self.volume
    }

    pub fn toggle(&mut self) {
        self.on = !self.on;
        if !self.on {
            self.beeper.stop();
        }
    }

    pub fn louder(&mut self) {
        self.set_volume(self.volume + LOUDER_BY);
    }

    pub fn quieter(&mut self) {
        self.set_volume(self.volume - LOUDER_BY);
    }

    fn set_volume(&mut self, volume: i16) {
        self.volume = volume.clamp(QUIETEST, LOUDEST);
        self.beeper.set_volume(self.volume << 8);
    }

    /// One tick of the player's glider. `vertical` is the speed it set, None when it left the
    /// player alone; `flying` is false on the ground, in water and in bed.
    pub fn glides(&mut self, flying: bool, vertical: Option<f64>) {
        self.missed = Some(0);
        if !flying {
            self.window = Window::default();
            self.beeper.aim(Tone::default());
        } else if let Some(average) = vertical.and_then(|v| self.window.add(v)) {
            self.beeper.aim(tone(average));
        }
    }

    /// The glider is gone.
    pub fn ends(&mut self) {
        self.missed = None;
        self.window = Window::default();
        self.beeper.stop();
    }

    /// 50 ms went by: without a word from the glider it falls silent after a while.
    pub fn step(&mut self) {
        if let Some(missed) = &mut self.missed {
            *missed += 1;
            if *missed > MISSED_MOST {
                self.missed = None;
                self.beeper.stop();
            }
        }
    }

    /// Whether the beeper runs. It may be silent while it does.
    pub fn sounds(&self) -> bool {
        self.on && self.missed.is_some()
    }

    /// The next eighth of a second.
    pub fn samples(&mut self, master: f32) -> Vec<i16> {
        self.beeper.samples(master)
    }

    /// What the beeper glides towards.
    pub fn aims_at(&self) -> Tone {
        self.beeper.aims_at()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn a_sink_is_one_long_deep_tone() {
        for (vertical, frequency) in [(-1.0, 300.0), (-0.32, 300.0), (-0.16, 450.0), (0.0, 600.0)] {
            let tone = tone(vertical);
            assert!(near(tone.frequency, frequency), "{vertical}");
            assert_eq!(tone.beeps, 0.0);
        }
    }

    #[test]
    fn a_climb_beeps_higher_and_faster() {
        for (vertical, frequency, beeps) in [
            (1e-12, 600.0, 4.0),
            (0.2, 1300.0, 14.0),
            (0.4, 2000.0, 24.0),
            (3.0, 2000.0, 24.0),
        ] {
            let tone = tone(vertical);
            assert!(near(tone.frequency, frequency), "{vertical}");
            assert!(near(tone.beeps, beeps), "{vertical}");
        }
    }

    #[test]
    fn the_volume_has_ten_steps() {
        let mut vario = Vario::new();
        assert_eq!((vario.volume(), vario.beeper.volume()), (8, 2048));
        vario.louder();
        assert_eq!((vario.volume(), vario.beeper.volume()), (10, 2560));
        for _ in 0..20 {
            vario.louder();
        }
        assert_eq!((vario.volume(), vario.beeper.volume()), (20, 5120));
        for _ in 0..20 {
            vario.quieter();
        }
        assert_eq!((vario.volume(), vario.beeper.volume()), (2, 512));
    }

    #[test]
    fn it_is_told_every_fifth_tick_of_flight() {
        let mut vario = Vario::new();
        for _ in 0..4 {
            vario.glides(true, Some(-0.052));
            assert_eq!(vario.aims_at(), Tone::default());
        }
        // A tick the glider leaves the player alone does not count.
        vario.glides(true, None);
        assert_eq!(vario.aims_at(), Tone::default());
        vario.glides(true, Some(-0.052));
        assert!(near(
            vario.aims_at().frequency,
            600.0 - 0.065 / 0.32 * 300.0
        ));
        // On the ground it is silent and counts from the start again.
        vario.glides(true, Some(-0.3));
        vario.glides(false, None);
        assert_eq!(vario.aims_at(), Tone::default());
        assert_eq!(vario.window, Window::default());
    }

    #[test]
    fn it_sounds_only_when_on_and_with_a_glider() {
        let mut vario = Vario::new();
        vario.glides(true, Some(-0.052));
        assert!(!vario.sounds());
        vario.toggle();
        assert!(vario.sounds());
        vario.toggle();
        assert!(!vario.sounds());
        vario.toggle();
        vario.ends();
        assert!(!vario.sounds());
    }

    #[test]
    fn it_falls_silent_when_the_glider_says_nothing() {
        let mut vario = Vario::new();
        vario.toggle();
        vario.glides(true, None);
        for _ in 0..11 {
            vario.step();
        }
        assert!(vario.sounds());
        vario.step();
        assert!(!vario.sounds());
        vario.glides(true, None);
        assert!(vario.sounds());
    }
}
