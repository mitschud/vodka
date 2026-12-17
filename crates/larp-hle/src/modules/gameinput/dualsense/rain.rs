//! Rain on the DualSense's actuators: soft, random taps, as drops on the pad,
//! as many as the rain is heavy. Mixed into what the haptics player sends,
//! before its synthetic gain; silence when it is dry, sheltered or paused.
//!
//! Ported from FloridaWeatherFix's DualSense rain haptics (kGierek's
//! integration: weather level, vehicle/indoors/underwater shelter, camera
//! look-up option) into the PS5-parity `dualsense` module.

use std::sync::atomic::{AtomicU32, Ordering};
use super::live;
use std::sync::LazyLock;

use super::{env, notch};

/// The pad's rate.
const RATE: f32 = 48_000.0;
/// Most drops sounding at once.
const MOST: usize = 24;

/// How heavy the rain falls now (0 dry to 1), as f32 bits: set from the
/// weather (`apps/larp` `rain`), played as [`Patter`] taps.
static RAIN_LEVEL: AtomicU32 = AtomicU32::new(0);
/// Whether the rain's first taps were logged.
static RAIN_PLAYED: AtomicU32 = AtomicU32::new(0);

/// `LARP_DS_RAIN`: `off`/`0`, `light`/`1` (0.02), `medium`/`2` (0.06,
/// default in the source F10 option), `hard`/`3` (0.12), or a raw float in
/// `0..=0.5`. Default `off` here, to keep all new behaviour off unless set.
fn rain_strength() -> f32 {
    if let Some(v) = live::f32("LARP_DS_RAIN") { return v.clamp(0.0, 0.5); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        let Ok(raw) = std::env::var("LARP_DS_RAIN") else {
            return 0.0;
        };
        let t = raw.trim();
        if t.is_empty() || env::off(t) {
            return 0.0;
        }
        match t.to_ascii_lowercase().as_str() {
            "light" => 0.02,
            "medium" => 0.06,
            "hard" => 0.12,
            _ => match t.parse::<f32>() {
                Ok(v) if v.is_finite() && v > 0.0 => v.clamp(0.0, 0.5),
                _ => 0.0,
            },
        }
    });
    *VALUE
}

/// `LARP_DS_RAIN_IN_VEHICLE`: `off`/`0` no rain in vehicles, `open`/`1`
/// only open vehicles (motorcycles, bicycles, boats; default), `all`/`2`
/// rain in every vehicle.
fn rain_in_vehicle() -> u8 {
    if let Some(v) = live::u64("LARP_DS_RAIN_IN_VEHICLE") { return v.min(2) as u8; }
    static VALUE: LazyLock<u8> = LazyLock::new(|| {
        match std::env::var("LARP_DS_RAIN_IN_VEHICLE")
            .ok()
            .map(|v| v.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("off" | "0" | "none" | "false") => 0,
            Some("all" | "2" | "true" | "on") => 2,
            _ => 1,
        }
    });
    *VALUE
}

/// `LARP_DS_RAIN_LOOK_UP`: `off`/`0` (default), `little`/`1` (15 deg),
/// `high`/`2` (40 deg).
fn rain_look_up() -> u8 {
    if let Some(v) = live::u64("LARP_DS_RAIN_LOOK_UP") { return v.min(2) as u8; }
    static VALUE: LazyLock<u8> = LazyLock::new(|| {
        match std::env::var("LARP_DS_RAIN_LOOK_UP")
            .ok()
            .map(|v| v.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("little" | "1" | "low") => 1,
            Some("high" | "2") => 2,
            _ => 0,
        }
    });
    *VALUE
}

fn open_vehicle(class: u8) -> bool {
    matches!(class, 8 | 13 | 14)
}

fn level_now() -> f32 {
    env::load_f32(&RAIN_LEVEL)
}

/// The stored, already gated rain level (0 dry to 1).
pub(super) fn level() -> f32 {
    level_now()
}

/// Whether the rain's taps play now (it rains on the player, the option on).
pub(super) fn playing() -> bool {
    level_now() > 0.0 && rain_strength() > 0.0
}

/// The loudest rain tap the option asks for (0: off).
pub(super) fn strength() -> f32 {
    rain_strength()
}

/// Weather's current rain level (0 dry to 1), already gated for shelter,
/// pause and camera look-up. Called from the title's weather thread.
pub(super) fn set_rain_from_weather(level: f32) {
    if rain_strength() <= 0.0 {
        env::store_f32(&RAIN_LEVEL, 0.0);
        return;
    }
    let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
    // In a vehicle: none, only open ones, or all.
    let veh_type = notch::in_vehicle_now();
    let class = notch::vehicle_class();
    let in_vehicle = veh_type;
    let open = class.is_some_and(open_vehicle);
    let sheltered = in_vehicle
        && match rain_in_vehicle() {
            0 => true,
            1 => !open,
            _ => false,
        };
    // Inside a building, or underwater (only on foot).
    let sheltered = sheltered
        || notch::indoors()
        || (!in_vehicle && notch::underwater());
    // Paused, in a menu or the map, or loading: no rain on the pad.
    let paused = !crate::vehicle::playing() || crate::mouselook::menu_or_paused().is_some();
    // A weather on its way to rain wets a little before drops fall: from
    // 0.15 up, as the rain shows.
    let level = ((level - 0.15) / 0.85).clamp(0.0, 1.0);
    // Only while the camera looks up, if asked (3 degrees of give at the edge).
    let looking_up = {
        use std::sync::atomic::AtomicBool;
        static UP: AtomicBool = AtomicBool::new(false);
        static NO_PITCH_LOGGED: AtomicBool = AtomicBool::new(false);
        let edge = match rain_look_up() {
            0 => None,
            1 => Some(15.0),
            _ => Some(40.0),
        };
        match (edge, larp_gpu::dlssfg::look_pitch()) {
            (None, _) => true,
            (Some(_), None) => {
                if !paused && !NO_PITCH_LOGGED.swap(true, Ordering::Relaxed) {
                    tracing::info!("rain haptics: no camera pitch (no upscaler?), rain taps whatever the camera looks at");
                }
                true
            }
            (Some(edge), Some(pitch)) => {
                let up = if UP.load(Ordering::Relaxed) { pitch > edge - 3.0 } else { pitch >= edge };
                if UP.swap(up, Ordering::Relaxed) != up {
                    tracing::info!(up, pitch, "rain haptics: camera looking up");
                }
                up
            }
        }
    };
    let level = if sheltered || paused || !looking_up { 0.0 } else { level };
    // The level as the log shows it, in twentieths: logged when it changes.
    static SHOWN: AtomicU32 = AtomicU32::new(u32::MAX);
    let shown = (level.clamp(0.0, 1.0) * 20.0).round() as u32;
    if SHOWN.swap(shown, Ordering::Relaxed) != shown && rain_strength() > 0.0 {
        tracing::info!(level, sheltered, paused, "rain haptics: rain on the pad");
    }
    env::store_f32(&RAIN_LEVEL, level);
}

/// Logs the first rain taps played once.
pub(super) fn note_played() {
    if RAIN_PLAYED.swap(1, Ordering::Relaxed) == 0 {
        tracing::info!(
            rain_level = level_now(),
            rain = rain_strength(),
            "rain haptics: first taps played"
        );
    }
}

/// One drop: a short, fast-fading tap.
#[derive(Clone, Copy, Debug)]
struct Drop {
    phase: f32,
    step: f32,
    amp: f32,
    fade: f32,
    left: f32,
    right: f32,
}

/// The taps of the rain, kept from one block to the next.
pub(super) struct Patter {
    seed: u64,
    drops: Vec<Drop>,
}

impl Patter {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            seed: seed | 1,
            drops: Vec::with_capacity(MOST),
        }
    }

    /// A number in 0..1 (xorshift).
    fn next(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Adds the rain to `out`: `level` how heavy it falls (0 dry to 1),
    /// `strength` the loudest tap (0 off).
    pub(super) fn add(&mut self, out: &mut [[f32; 2]], level: f32, strength: f32) {
        let level = level.clamp(0.0, 1.0);
        if level <= 0.0 || strength <= 0.0 {
            self.drops.clear();
            return;
        }
        // From a drizzle's few taps a second to a downpour's many.
        let per_sample = (10.0 + 40.0 * level) / RATE;
        for frame in out.iter_mut() {
            if self.drops.len() < MOST && self.next() < per_sample {
                let freq = 110.0 + 110.0 * self.next();
                let tau = (0.010 + 0.020 * self.next()) * RATE;
                let pan = self.next();
                let amp = strength * (0.35 + 0.65 * self.next()) * (0.3 + 0.7 * level);
                self.drops.push(Drop {
                    phase: 0.0,
                    step: std::f32::consts::TAU * freq / RATE,
                    amp,
                    fade: (-1.0 / tau).exp(),
                    left: 1.0 - 0.7 * pan,
                    right: 0.3 + 0.7 * pan,
                });
            }
            let (mut l, mut r) = (0.0, 0.0);
            for d in &mut self.drops {
                let s = d.amp * d.phase.sin();
                l += s * d.left;
                r += s * d.right;
                d.phase += d.step;
                d.amp *= d.fade;
            }
            self.drops.retain(|d| d.amp > 0.0005);
            frame[0] = (frame[0] + l).clamp(-1.0, 1.0);
            frame[1] = (frame[1] + r).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn energy(level: f32, strength: f32) -> (f32, f32) {
        let mut patter = Patter::new(7);
        let mut out = vec![[0.0f32; 2]; 48_000];
        patter.add(&mut out, level, strength);
        let sum: f32 = out.iter().map(|f| f[0].abs() + f[1].abs()).sum();
        let peak = out.iter().map(|f| f[0].abs().max(f[1].abs())).fold(0.0, f32::max);
        (sum, peak)
    }

    #[test]
    fn dry_or_off_is_silent() {
        assert_eq!(energy(0.0, 0.2).0, 0.0);
        assert_eq!(energy(0.8, 0.0).0, 0.0);
    }

    #[test]
    fn heavier_rain_taps_more_and_stays_in_range() {
        let (drizzle, _) = energy(0.1, 0.15);
        let (downpour, peak) = energy(1.0, 0.15);
        assert!(drizzle > 0.0);
        assert!(downpour > 3.0 * drizzle, "{downpour} vs {drizzle}");
        assert!(peak <= 1.0);
        assert!(energy(1.0, 0.3).0 > downpour);
    }

    #[test]
    fn it_adds_to_what_plays() {
        let mut patter = Patter::new(3);
        let mut out = vec![[0.5f32; 2]; 4800];
        patter.add(&mut out, 0.0, 0.2);
        assert!(out.iter().all(|f| f == &[0.5, 0.5]));
    }
}
