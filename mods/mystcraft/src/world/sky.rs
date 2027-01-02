use crate::age::spec::{Gradient, Sky};

pub const DAY: f32 = 24000.0;

pub fn time_of_day(day_time: i64) -> f32 {
    day_time.rem_euclid(24000) as f32
}

pub fn sample(gradient: &Gradient, time: f32) -> Option<[f32; 3]> {
    let stops = &gradient.stops;
    let first = stops.iter().min_by(|a, b| a.ticks.total_cmp(&b.ticks))?;
    let last = stops.iter().max_by(|a, b| a.ticks.total_cmp(&b.ticks))?;
    if time < first.ticks || time >= last.ticks {
        let into = if time >= last.ticks {
            time - last.ticks
        } else {
            time + DAY - last.ticks
        };
        let span = first.ticks + DAY - last.ticks;
        return Some(mix(last.colour, first.colour, ratio(into, span)));
    }
    let before = stops
        .iter()
        .filter(|s| s.ticks <= time)
        .max_by(|a, b| a.ticks.total_cmp(&b.ticks))?;
    let after = stops
        .iter()
        .filter(|s| s.ticks > time)
        .min_by(|a, b| a.ticks.total_cmp(&b.ticks))?;
    let t = ratio(time - before.ticks, after.ticks - before.ticks);
    Some(mix(before.colour, after.colour, t))
}

pub fn blend<'a>(providers: impl Iterator<Item = &'a Gradient>, time: f32) -> Option<[f32; 3]> {
    providers
        .filter_map(|g| sample(g, time))
        .reduce(|acc, c| mix(acc, c, 0.5))
}

pub fn sky_colour(sky: &Sky, time: f32) -> Option<[f32; 3]> {
    blend(sky.sky_colour.iter().chain(&sky.night_colour), time)
}

pub fn fog(sky: &Sky, time: f32) -> Option<[f32; 3]> {
    blend(sky.fog.iter(), time)
}

pub fn cloud(sky: &Sky, time: f32) -> Option<[f32; 3]> {
    blend(sky.cloud.iter(), time)
}

pub fn sunset(sky: &Sky, time: f32) -> Option<[f32; 3]> {
    sky.sunset.as_ref().and_then(|g| sample(g, time))
}

fn ratio(part: f32, span: f32) -> f32 {
    if span <= 0.0 {
        0.0
    } else {
        (part / span).clamp(0.0, 1.0)
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
