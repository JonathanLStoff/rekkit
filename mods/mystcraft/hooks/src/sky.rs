use ex::age::spec::{AgeSpec, Rain};
use ex::client::render_sky::{
    Quad, background_quads, moon_quads, rainbow_quads, star_quads, sun_quads,
};
use ex::world::sky::{cloud, fog, time_of_day};
use mod_api::*;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

const SKY: &str = "mystcraft:sky";
const SKY_QUAD_BUDGET: usize = 2500;

#[derive(PayloadCodec)]
struct Sky {
    spec: String,
}

static TO_CLIENT: OnceLock<ToClient<Sky>> = OnceLock::new();
static SPEC: Mutex<Option<Arc<AgeSpec>>> = Mutex::new(None);
static RAINBOW: Mutex<Vec<Quad>> = Mutex::new(Vec::new());
static DAY_TIME: AtomicI64 = AtomicI64::new(6000);

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn current() -> Option<Arc<AgeSpec>> {
    lock(&SPEC).clone()
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_client = version.play_to_client_typed::<Sky>(PayloadId(SKY.into()), |sky, _| {
        let spec = ::serde_json::from_str::<AgeSpec>(&sky.spec)
            .ok()
            .map(Arc::new);
        *lock(&RAINBOW) = spec
            .as_ref()
            .map_or_else(Vec::new, |s| rainbow_quads(&s.sky));
        *lock(&SPEC) = spec;
        Ok(())
    });
    let _ = TO_CLIENT.set(to_client);
}

pub fn send(host: &mut dyn ServerHost, player: PlayerRef, spec: Option<&AgeSpec>) {
    let Some(to_client) = TO_CLIENT.get() else {
        return;
    };
    let spec = spec
        .and_then(|s| ::serde_json::to_string(s).ok())
        .unwrap_or_default();
    let _ = to_client.send(host, player, &Sky { spec });
}

pub fn sky_environment(event: &mut SkyEnvironmentEvent) {
    DAY_TIME.store(event.day_time, Ordering::Relaxed);
    let Some(spec) = current() else {
        return;
    };
    let level = |rain: Rain| match rain {
        Rain::Natural | Rain::Cycle { .. } => None,
        Rain::Off => Some(0.0),
        Rain::On => Some(1.0),
    };
    if let Some(rain) = level(spec.weather.rain) {
        event.rain = rain;
    }
    if let Some(thunder) = level(spec.weather.thunder) {
        event.thunder = thunder;
    }
}

pub fn compute_fog_color(event: &mut ComputeFogColorEvent<'_>) {
    let Some(spec) = current() else {
        return;
    };
    let time = time_of_day(DAY_TIME.load(Ordering::Relaxed));
    if let Some(rgb) = fog(&spec.sky, time) {
        *event.rgb = rgb;
    }
}

pub fn render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterSky) {
        return;
    }
    let Some(spec) = current() else {
        return;
    };
    let Some(camera) = host.camera() else {
        return;
    };
    let time = DAY_TIME.load(Ordering::Relaxed);
    let mut quads: Vec<WorldQuad> = [
        background_quads(&spec.sky, time),
        sun_quads(&spec.sky, time),
        moon_quads(&spec.sky, time),
        star_quads(&spec.sky, time),
    ]
    .into_iter()
    .flatten()
    .map(|quad| world_quad(quad, camera.position))
    .collect();
    quads.extend(
        lock(&RAINBOW)
            .iter()
            .cloned()
            .map(|quad| world_quad(quad, camera.position)),
    );
    quads.truncate(SKY_QUAD_BUDGET);
    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
}

fn world_quad(quad: Quad, at: [f64; 3]) -> WorldQuad {
    WorldQuad::new(
        quad.corners
            .map(|p| std::array::from_fn(|i| at[i] + f64::from(p[i]))),
        argb(quad.colour, quad.alpha),
        WorldDepth::Tested,
    )
}

fn argb(rgb: [f32; 3], alpha: f32) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(alpha) << 24) | (byte(rgb[0]) << 16) | (byte(rgb[1]) << 8) | byte(rgb[2])
}

pub fn compute_cloud_color(event: &mut ComputeCloudColorEvent<'_>) {
    let Some(spec) = current() else {
        return;
    };
    let time = time_of_day(DAY_TIME.load(Ordering::Relaxed));
    match cloud(&spec.sky, time) {
        Some([r, g, b]) => *event.color = [r, g, b, event.color[3]],
        None => event.color[3] = 0.0,
    }
}
