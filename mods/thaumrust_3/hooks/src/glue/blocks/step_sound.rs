//! A sound of the mod's own for a block (`JarStepSound`): one for breaking, placing, steps, falls and hits.
//!
//! Block JSON can only name a vanilla block's sounds, so the game asks here instead. The crystals
//! (`crystal_sound`), the two jars, the magic mirror and the flux goo attach it.

use mod_api::*;

/// BlockJar:14, for the warded jar and the brain in a jar. A jar of essentia is an item that places a warded jar.
pub const JAR: StepSound = StepSound::new(tc::brain_jar::JAR_SOUND, 1.0, 1.0);

/// BlockMirror:17, for the magic mirror: the jar's sound, quieter and higher.
pub const MIRROR: StepSound = StepSound::new(tc::brain_jar::JAR_SOUND, 0.5, 2.0);

/// BlockFluxGoo:21, for the flux goo: the original never shipped the file it names, so its goo is silent. Ours
/// has no such sound event either, and the game plays nothing for it.
pub const GORE: StepSound = StepSound::new("thaumrust_3:gore", 1.0, 1.0);

/// A block part; it holds the sound event's id, its volume and its pitch.
#[derive(Clone, Copy)]
pub struct StepSound {
    id: &'static str,
    volume: f32,
    pitch: f32,
}

impl StepSound {
    pub const fn new(id: &'static str, volume: f32, pitch: f32) -> Self {
        Self { id, volume, pitch }
    }

    fn kind(self) -> BlockSoundType {
        BlockSoundType {
            volume: self.volume,
            pitch: self.pitch,
            break_sound: self.id.into(),
            step: self.id.into(),
            place: self.id.into(),
            hit: self.id.into(),
            fall: self.id.into(),
        }
    }

    /// What is heard while one is mined, with the game's own factors for a hit.
    fn hit(self, pos: BlockPos) -> SoundPlay {
        let kind = self.kind();
        let middle = [pos.x, pos.y, pos.z].map(|at| f64::from(at) + 0.5);
        let mut sound = SoundPlay::at(&kind.hit, SoundSource::Blocks, middle);
        sound.volume = (kind.volume + 1.0) / 8.0;
        sound.pitch = kind.pitch * 0.5;
        sound
    }
}

#[mod_api::horizon_part]
impl BlockPart for StepSound {
    fn sound_type(&self, _: &dyn LoopContext, event: &mut SoundTypeEvent<'_>) {
        *event.sound = self.kind();
    }

    /// `sound_type` is not asked for this one.
    fn play_hit_sound(&self, host: &mut dyn ClientHost, event: &mut PlayHitSoundEvent) -> Flow {
        host.play_local_sound(&self.hit(event.pos), 0);
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::super::crystal_sound::CRYSTAL;
    use super::*;

    #[test]
    fn every_sound_of_a_block_is_its_own() {
        for (of, id, volume_and_pitch) in [
            (CRYSTAL, "thaumrust_3:crystal", [1.0, 1.0]),
            (JAR, "thaumrust_3:jar", [1.0, 1.0]),
            (MIRROR, "thaumrust_3:jar", [0.5, 2.0]),
            (GORE, "thaumrust_3:gore", [1.0, 1.0]),
        ] {
            let kind = of.kind();
            for name in [
                &kind.break_sound,
                &kind.step,
                &kind.place,
                &kind.hit,
                &kind.fall,
            ] {
                assert_eq!(&**name, id);
            }
            assert_eq!([kind.volume, kind.pitch], volume_and_pitch);
        }
    }

    #[test]
    fn a_hit_is_quiet_and_low() {
        let at = BlockPos { x: 1, y: 2, z: -3 };
        let sound = JAR.hit(at);
        assert_eq!([sound.volume, sound.pitch], [0.25, 0.5]);
        let sound = MIRROR.hit(at);
        assert_eq!([sound.volume, sound.pitch], [0.1875, 1.0]);
    }

    #[test]
    fn the_sound_events_exist() {
        let sounds = include_str!("../../../../content/assets/thaumrust_3/sounds.json");
        assert!(sounds.contains("\"crystal\": {"));
        assert!(sounds.contains("\"jar\": {"));
    }

    #[test]
    fn the_goo_is_silent() {
        let sounds = include_str!("../../../../content/assets/thaumrust_3/sounds.json");
        assert!(!sounds.contains("\"gore\""));
    }
}
