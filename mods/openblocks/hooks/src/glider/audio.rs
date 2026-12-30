//! The variometer's sound, handed to the game's mixer an eighth of a second at a time.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::glider::beeper::RATE;
use ox::glider::vario::Vario;

/// So much is always ready: more than the longest tick, and little enough that the tone follows the
/// flight.
const READY_MS: u32 = 200;
const START_MS: u32 = 100;

static VARIO: Mutex<Vario> = Mutex::new(Vario::new());
static STREAM: Mutex<Stream> = Mutex::new(Stream::Closed);

enum Stream {
    Closed,
    Open(AudioStreamRef),
    /// The game has no sound to give. Asked again when the variometer is switched on again.
    Refused,
}

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn with_vario<R>(act: impl FnOnce(&mut Vario) -> R) -> R {
    act(&mut lock(&VARIO))
}

/// One tick of the player's own glider.
pub fn glides(flying: bool, vertical: Option<f64>) {
    with_vario(|vario| vario.glides(flying, vertical));
}

pub fn ends() {
    with_vario(Vario::ends);
}

/// Goes on while the game stands still: then the glider says nothing and it falls silent.
pub fn client_tick_post(host: &dyn ClientHost) {
    let mut vario = lock(&VARIO);
    vario.step();
    let mut stream = lock(&STREAM);
    if !vario.sounds() {
        if let Stream::Open(open) = &*stream {
            open.stop();
        }
        *stream = Stream::Closed;
        return;
    }
    if let Stream::Closed = *stream {
        *stream = open(host);
    }
    let Stream::Open(open) = &*stream else {
        return;
    };
    // The game's mixer turns the samples down by the main volume itself.
    let master = if host.sound_source_scale(SoundSource::Master) > 0.0 {
        1.0
    } else {
        0.0
    };
    while open.buffered_ms() < READY_MS {
        if open.push(&vario.samples(master)) == 0 {
            break;
        }
    }
}

fn open(host: &dyn ClientHost) -> Stream {
    let spec = StreamSpec::new(RATE, 1, SoundSource::Master).with_prebuffer_ms(START_MS);
    match host.open_audio_stream(&spec) {
        Ok(stream) => Stream::Open(stream),
        Err(error) => {
            log::warn!("the variometer stays silent: {error}");
            Stream::Refused
        }
    }
}
