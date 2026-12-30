//! The variometer's sound (`BeepGenerator`), an eighth of a second at a time.

use std::f64::consts::TAU;

use super::vario::Tone;

/// Samples a second, on one channel.
pub const RATE: u32 = 44_100;
/// Samples in a part.
pub const PART: usize = 5512;
/// How far the tone glides within a part, in Hz.
const GLIDE: f64 = 50.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Beeper {
    volume: i16,
    /// Where the wave stands, so that the next part goes on without a click.
    phase: f64,
    /// Samples into a beep and the pause after it.
    beat: u32,
    tone: f64,
    aim: Tone,
}

impl Beeper {
    pub const fn new(volume: i16) -> Self {
        Self {
            volume,
            phase: 0.0,
            beat: 0,
            tone: 0.0,
            aim: Tone {
                frequency: 0.0,
                beeps: 0.0,
            },
        }
    }

    pub fn volume(&self) -> i16 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: i16) {
        self.volume = volume;
    }

    pub fn aim(&mut self, tone: Tone) {
        self.aim = tone;
    }

    pub fn aims_at(&self) -> Tone {
        self.aim
    }

    /// Silent; the next start begins a new wave.
    pub fn stop(&mut self) {
        *self = Self::new(self.volume);
    }

    /// How long a beep is, and the pause after it; None for one long tone.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "as in Java"
    )]
    fn beep(&self) -> Option<u32> {
        (self.aim.beeps > 0.0).then(|| (f64::from(RATE) / self.aim.beeps) as u32)
    }

    /// The next part. `master` is the game's main volume, 0 to 1.
    pub fn samples(&mut self, master: f32) -> Vec<i16> {
        let from = if self.tone != 0.0 && self.aim.frequency != 0.0 {
            let from = self.tone;
            self.tone += (self.aim.frequency - from).clamp(-GLIDE, GLIDE);
            from
        } else {
            self.tone = self.aim.frequency;
            self.tone
        };
        if from == 0.0 && self.tone == 0.0 || master == 0.0 {
            return vec![0; PART];
        }
        let amplitude = f64::from((f32::from(self.volume) * master).max(2.0));
        let seconds = |sample: u32| f64::from(sample) / f64::from(RATE);
        let part = u32::try_from(PART).unwrap_or(0);
        let sweep = (self.tone - from) / seconds(part);
        let start = self.phase;
        let phase = |sample: u32| {
            let t = seconds(sample);
            start + TAU * (from + sweep / 2.0 * t) * t
        };
        let beep = self.beep();
        let samples = (0..part)
            .map(|sample| {
                let on = beep.is_none_or(|length| {
                    let on = self.beat < length;
                    // One more sample of pause than of tone.
                    self.beat = if self.beat >= 2 * length {
                        0
                    } else {
                        self.beat + 1
                    };
                    on
                });
                #[expect(clippy::cast_possible_truncation, reason = "the volume is an i16")]
                let value = (amplitude * phase(sample).sin()) as i16;
                if on {
                    value
                } else {
                    0
                }
            })
            .collect();
        self.phase = phase(part) % TAU;
        samples
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sounding(frequency: f64, beeps: f64) -> Beeper {
        let mut beeper = Beeper::new(2048);
        beeper.aim(Tone { frequency, beeps });
        beeper
    }

    /// Whole waves in the samples: how often they go up through 0.
    fn waves(samples: &[i16]) -> usize {
        samples.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count()
    }

    #[test]
    fn a_part_is_an_eighth_of_a_second_of_the_tone() {
        let samples = sounding(600.0, 0.0).samples(1.0);
        assert_eq!(samples.len(), 5512);
        assert!((74..=75).contains(&waves(&samples)), "{}", waves(&samples));
        let (low, high) = (samples.iter().min(), samples.iter().max());
        assert!(high >= Some(&2040) && high <= Some(&2048), "{high:?}");
        assert!(low <= Some(&-2040) && low >= Some(&-2048), "{low:?}");
    }

    #[test]
    fn the_first_tone_is_there_at_once_and_the_next_is_glided_to() {
        let mut beeper = sounding(300.0, 0.0);
        beeper.samples(1.0);
        assert_eq!(beeper.tone, 300.0);
        beeper.aim(Tone {
            frequency: 420.0,
            beeps: 0.0,
        });
        let tones: Vec<f64> = (0..4)
            .map(|_| {
                beeper.samples(1.0);
                beeper.tone
            })
            .collect();
        assert_eq!(tones, [350.0, 400.0, 420.0, 420.0]);
        beeper.aim(Tone {
            frequency: 300.0,
            beeps: 0.0,
        });
        beeper.samples(1.0);
        assert_eq!(beeper.tone, 370.0);
    }

    #[test]
    fn the_wave_goes_on_from_part_to_part() {
        let mut beeper = sounding(437.0, 0.0);
        let first = beeper.samples(1.0);
        beeper.aim(Tone {
            frequency: 900.0,
            beeps: 0.0,
        });
        let second = beeper.samples(1.0);
        // Between two samples of 450 Hz a wave of 2048 moves by at most 2048 * 2 pi * 450 / 44100.
        let step = i32::from(second[0]) - i32::from(first[5511]);
        assert!(step.abs() <= 133, "{step}");
        assert!(beeper.phase < TAU);
    }

    #[test]
    fn beeps_are_half_on_and_half_off() {
        // 44100 / 14 = 3150 samples on, 3151 off.
        let mut beeper = sounding(1300.0, 14.0);
        let mut samples = beeper.samples(1.0);
        samples.extend(beeper.samples(1.0));
        let loud = |part: &[i16]| part.iter().any(|&s| s.abs() > 1000);
        assert!(loud(&samples[3000..3150]) && !loud(&samples[3150..6301]));
        assert!(loud(&samples[6301..6500]));
        assert_eq!(sounding(600.0, 4.0).beep(), Some(11_025));
        assert_eq!(sounding(2000.0, 24.0).beep(), Some(1837));
        assert_eq!(sounding(600.0, 0.0).beep(), None);
    }

    #[test]
    fn it_is_silent_without_a_tone_or_without_the_main_volume() {
        assert!(sounding(0.0, 0.0).samples(1.0).iter().all(|&s| s == 0));
        assert!(sounding(600.0, 0.0).samples(0.0).iter().all(|&s| s == 0));
        // Never quieter than 2 while there is any volume.
        let quiet = sounding(600.0, 0.0).samples(0.0001);
        assert!(quiet.iter().any(|&s| s != 0));
    }
}
