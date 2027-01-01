use std::error::Error;
use std::fs::File;
use std::num::{NonZeroU32, NonZeroU8};
use std::path::{Path, PathBuf};

use atome::import;
use atome::plugins::{atome as effects, scan, Plugin};
use vorbis_rs::VorbisEncoderBuilder;

const BLOCK: usize = 512;
const IMAGER: &str = "iZotope/Ozone Imager 2.vst3";
const IMAGER_STATE: &[u8] = include_bytes!("../ozone-imager-2.state");

fn imager(rate: usize) -> Result<Plugin, Box<dyn Error>> {
    let bundle: PathBuf = scan::default_vst3_folders()
        .iter()
        .map(|folder| folder.join(IMAGER))
        .find(|path| path.exists())
        .ok_or("iZotope Ozone Imager 2 is not installed (free from iZotope)")?;
    let found = scan::vst3_bundle(&bundle)?;
    let mut plugin = found.first().ok_or("Ozone Imager 2 holds no plugin")?.plugin(BLOCK, rate, 2);
    plugin.load()?;
    plugin.set_state(IMAGER_STATE)?;
    Ok(plugin)
}

fn edit(input: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let decoded = import::decode(input)?;
    let rate = decoded.sample_rate;
    let samples = decoded.samples.to_vec::<f32>();
    let mut audio: Vec<f32> = match decoded.channels {
        1 => samples.iter().flat_map(|&sample| [sample, sample]).collect(),
        2 => samples,
        other => return Err(format!("{other} channels").into()),
    };
    audio.resize((audio.len() / 2 + rate as usize / 50) * 2, 0.0);
    let frames = audio.len();
    audio.resize(frames.next_multiple_of(BLOCK * 2), 0.0);

    let mut chain = [
        effects::saturation(rate).with_params("mix: 0.3")?,
        effects::eq(rate).with_params("low_gain_db: 3, low_freq_hz: 159")?,
        imager(rate as usize)?,
    ];
    for block in audio.chunks_mut(BLOCK * 2) {
        for plugin in &mut chain {
            plugin.apply(block, 2)?;
        }
    }
    audio.truncate(frames);
    let peak = audio.iter().fold(0f32, |peak, sample| peak.max(sample.abs()));
    let level = if peak > 0.98 { 0.98 / peak } else { 1.0 };
    let side = |offset: usize| -> Vec<f32> { audio.iter().skip(offset).step_by(2).map(|s| s * level).collect() };

    let rate = NonZeroU32::new(rate).ok_or("no sample rate")?;
    let channels = NonZeroU8::new(2).ok_or("no channels")?;
    let mut encoder = VorbisEncoderBuilder::new(rate, channels, File::create(output)?)?.build()?;
    encoder.encode_audio_block([side(0), side(1)])?;
    encoder.finish()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() || paths.len() % 2 != 0 {
        return Err("usage: rekkit-sounds <in.ogg> <out.ogg> [<in.ogg> <out.ogg> ...]".into());
    }
    for pair in paths.chunks(2) {
        edit(&pair[0], &pair[1]).map_err(|error| format!("{}: {error}", pair[0].display()))?;
    }
    Ok(())
}
