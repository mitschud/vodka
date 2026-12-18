//! Rain on the DualSense's actuators: soft, random taps, as drops on the pad,
//! as many as the rain is heavy. Mixed into what the haptics player sends,
//! before its synthetic gain; silence when it is dry, sheltered or paused.
//!
//! The rain level comes from the title's live local rain (`CWeather::UpdateRain`,
//! the value `MISC::GET_RAIN_LEVEL` returns), so it follows the cloud and
//! precipitation simulation around the camera instead of the weather schedule.
//! Overhead cover is tested with the title's own collision shape test straight
//! up from the player, so roofs, bridges and interiors silence the taps while
//! open sky lets them through.
//!
//! Ported from FloridaWeatherFix's DualSense rain haptics (kGierek's
//! integration: weather level, vehicle shelter, camera look-up
//! option) into the PS5-parity `dualsense` module.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

use super::live;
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

/// `LARP_DS_RAIN`: `off`/`0`, `light`/`1` (0.003), `medium`/`2` (0.008,
/// default in the source F10 option), `hard`/`3` (0.018), or a raw float in
/// `0..=0.5`. Default `off` here, to keep all new behaviour off unless set.
/// Values are pre-gain: the haptics player multiplies them by the synthetic
/// gain (24 dB in the recommended tune), so the old 0.02/0.06/0.12 made light
/// rain a full-scale rumble.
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
            "light" => 0.003,
            "medium" => 0.008,
            "hard" => 0.018,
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

/// Title globals / functions for the overhead cover probe (build 1.0.2.1).
const LOCAL_PLAYER: usize = 0x0AB5_6E38;
const ENTITY_TYPE_PED: u8 = 3;
const PACKED_POSITION: usize = 0x70;
const PACKED_SECTOR: usize = 0x7C;
/// `SHAPETEST::START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE` implementation.
const SHAPE_PROBE: usize = 0x0447_E110;
/// `SHAPETEST::GET_SHAPE_TEST_RESULT` implementation.
const SHAPE_RESULT: usize = 0x01AB_A1A0;
/// The title's global native mutex and its lock/unlock helpers (as its shape
/// test native stubs take them).
const SCRIPT_MUTEX: usize = 0x0AAD_44E0;
const LOCK_MUTEX: usize = 0x4B40;
const UNLOCK_MUTEX: usize = 0x4D9_DAB0;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct ProbeVec([f32; 4]);

#[repr(C)]
#[derive(Clone, Copy)]
struct EntityHandle([u64; 2]);

type ShapeProbeFn = unsafe extern "system" fn(
    start: *const ProbeVec,
    end: *const ProbeVec,
    flags: i32,
    ignore_entity: *const EntityHandle,
    mode: i32,
) -> i32;
type ShapeResultFn = unsafe extern "system" fn(
    handle: i32,
    hit: *mut i32,
    end: *mut ProbeVec,
    normal: *mut ProbeVec,
    entity: *mut EntityHandle,
    include_material: bool,
) -> u32;

/// The local player's world position, read from the title's ped pool slot
/// (`+0x70` local f32 xyz, `+0x7c` sector: low i16 x, high i16 y; world =
/// local + 32 × sector).
fn local_player_position(base: usize) -> Option<[f32; 3]> {
    if base == 0 {
        return None;
    }
    // SAFETY: fixed title globals, pointer checked before each read; all reads
    // are plain aligned fields of the live local player ped.
    unsafe {
        let player = ((base + LOCAL_PLAYER) as *const u64).read_unaligned() as usize;
        if player < 0x1_0000 || (player >> 47) != 0 || (player & 3) != 0 {
            return None;
        }
        if ((player + 0x30) as *const u8).read() != ENTITY_TYPE_PED {
            return None;
        }
        let x = ((player + PACKED_POSITION) as *const f32).read_unaligned();
        let y = ((player + PACKED_POSITION + 4) as *const f32).read_unaligned();
        let z = ((player + PACKED_POSITION + 8) as *const f32).read_unaligned();
        let sector = ((player + PACKED_SECTOR) as *const u32).read_unaligned();
        let sx = f32::from((sector & 0xffff) as u16 as i16);
        let sy = f32::from((sector >> 16) as u16 as i16);
        let pos = [x + 32.0 * sx, y + 32.0 * sy, z];
        pos.iter().all(|v| v.is_finite()).then_some(pos)
    }
}

/// Runs `f` holding the title's global native mutex (the shape test stubs do
/// the same). The lock is recursive for the title thread.
unsafe fn with_native_lock<R>(base: usize, f: impl FnOnce() -> R) -> R {
    // SAFETY: mapped title functions for this exact build, with its mutex.
    unsafe {
        let lock: extern "system" fn(usize) = std::mem::transmute(base + LOCK_MUTEX);
        let unlock: extern "system" fn(usize) = std::mem::transmute(base + UNLOCK_MUTEX);
        let mutex = base + SCRIPT_MUTEX;
        lock(mutex);
        let result = f();
        unlock(mutex);
        result
    }
}

/// Submits a synchronous line probe straight up from `pos` and returns its
/// handle (0 if the query could not be made).
fn submit_roof_probe(base: usize, pos: [f32; 3]) -> i32 {
    let start = ProbeVec([pos[0], pos[1], pos[2] + 2.0, 0.0]);
    let end = ProbeVec([pos[0], pos[1], pos[2] + 50.0, 0.0]);
    let ignore = EntityHandle([0; 2]);
    // SAFETY: the validated title function; `start`/`end` are 16-byte aligned
    // packed Vector3s, `ignore` a zeroed entity handle (none).
    unsafe {
        let probe: ShapeProbeFn = std::mem::transmute(base + SHAPE_PROBE);
        with_native_lock(base, || probe(&start, &end, -1, &ignore, 7))
    }
}

/// Polls a shape test result: `(status, hit, hit_z)`.
fn poll_roof_probe(base: usize, handle: i32) -> (u32, bool, f32) {
    let mut hit: i32 = 0;
    let mut end = ProbeVec([0.0; 4]);
    let mut normal = ProbeVec([0.0; 4]);
    let mut entity = EntityHandle([0; 2]);
    // SAFETY: the validated title function; all out pointers are aligned and
    // live through the call.
    unsafe {
        let result: ShapeResultFn = std::mem::transmute(base + SHAPE_RESULT);
        let status = with_native_lock(base, || {
            result(handle, &mut hit, &mut end, &mut normal, &mut entity, false)
        });
        (status, hit != 0, end.0[2])
    }
}

struct CoverState {
    handle: i32,
    submitted_ms: u64,
    next_probe_ms: u64,
    covered: bool,
    clear_streak: u8,
    failed_logged: bool,
}

static COVER: Mutex<CoverState> = Mutex::new(CoverState {
    handle: 0,
    submitted_ms: 0,
    next_probe_ms: 0,
    covered: false,
    clear_streak: 0,
    failed_logged: false,
});

/// How often the overhead cover probe runs while rain is falling.
const PROBE_INTERVAL_MS: u64 = 120;

/// Whether the title's collision world has something solid straight above the
/// local player (a roof, bridge, ceiling, overhang). Re-probes every
/// [`PROBE_INTERVAL_MS`] and keeps the previous answer between probes;
/// clearing needs two clear probes in a row so an edge doesn't flicker.
fn roof_cover(base: usize, enabled: bool) -> bool {
    let Some(pos) = local_player_position(base) else {
        let mut state = COVER.lock().unwrap_or_else(|e| e.into_inner());
        state.covered = false;
        state.clear_streak = 0;
        state.next_probe_ms = 0;
        return false;
    };
    if !enabled {
        let mut state = COVER.lock().unwrap_or_else(|e| e.into_inner());
        state.covered = false;
        state.clear_streak = 0;
        state.next_probe_ms = 0;
        return false;
    }
    let now = env::now_ms();
    let mut state = COVER.lock().unwrap_or_else(|e| e.into_inner());
    let apply = |state: &mut CoverState, hit: bool, hit_z: f32| {
        if hit {
            let was = state.covered;
            state.covered = true;
            state.clear_streak = 0;
            if !was {
                tracing::info!(hit_z, "rain haptics: covered overhead");
            }
        } else if state.covered {
            state.clear_streak = state.clear_streak.saturating_add(1);
            if state.clear_streak >= 2 {
                state.covered = false;
                state.clear_streak = 0;
                tracing::info!("rain haptics: open sky");
            }
        } else {
            state.clear_streak = 0;
        }
    };
    if state.handle != 0 {
        let (status, hit, hit_z) = poll_roof_probe(base, state.handle);
        match status {
            2 => {
                state.handle = 0;
                apply(&mut state, hit, hit_z);
            }
            0 => state.handle = 0,
            _ => {
                if now.saturating_sub(state.submitted_ms) > 1000 {
                    state.handle = 0;
                }
            }
        }
    }
    if state.handle == 0 && now >= state.next_probe_ms {
        let handle = submit_roof_probe(base, pos);
        state.next_probe_ms = now.saturating_add(PROBE_INTERVAL_MS);
        if handle == 0 {
            if !state.failed_logged {
                state.failed_logged = true;
                tracing::warn!("rain haptics: roof probe unavailable; rain plays without cover check");
            }
            state.covered = false;
            state.clear_streak = 0;
        } else {
            state.handle = handle;
            state.submitted_ms = now;
            let (status, hit, hit_z) = poll_roof_probe(base, handle);
            match status {
                2 => {
                    state.handle = 0;
                    apply(&mut state, hit, hit_z);
                }
                0 => state.handle = 0,
                _ => {}
            }
        }
    }
    state.covered
}

/// The title camera's pitch, if available, and the look-up boost threshold
/// (degrees) with its multiplier. Returns `(threshold, boost)` for a mode.
fn look_up_rule(mode: u8) -> Option<(f32, f32)> {
    match mode {
        1 => Some((15.0, 1.5)),
        2 => Some((40.0, 2.0)),
        _ => None,
    }
}

/// Applies the look-up option to the rain level: unlike the old gate this
/// boosts the level while the camera looks up and leaves it untouched
/// otherwise. `was_up` adds 3 degrees of hysteresis.
fn apply_look_up(level: f32, mode: u8, pitch: Option<f32>, was_up: bool) -> (f32, bool) {
    let Some((threshold, boost)) = look_up_rule(mode) else {
        return (level, false);
    };
    let Some(pitch) = pitch else {
        return (level, false);
    };
    let up = if was_up {
        pitch > threshold - 3.0
    } else {
        pitch >= threshold
    };
    let level = if up {
        (level * boost).min(1.0)
    } else {
        level
    };
    (level, up)
}

static LOOK_UP_ACTIVE: AtomicBool = AtomicBool::new(false);
static NO_PITCH_LOGGED: AtomicBool = AtomicBool::new(false);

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

/// The title's live local rain level (0 dry to 1), gated for shelter, cover,
/// pause and the optional camera look-up boost. Called from the title's
/// weather thread.
pub(super) fn set_rain_from_weather(level: f32) {
    let strength = rain_strength();
    if strength <= 0.0 {
        env::store_f32(&RAIN_LEVEL, 0.0);
        return;
    }
    let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { 0.0 };
    // In a vehicle: none, only open ones, or all.
    let in_vehicle = notch::in_vehicle_now();
    let class = notch::vehicle_class();
    let open = class.is_some_and(open_vehicle);
    let vehicle_sheltered = in_vehicle
        && match rain_in_vehicle() {
            0 => true,
            1 => !open,
            _ => false,
        };
    // Closed vehicles are sheltered; there is no reliable underwater flag
    // (the ped byte tried earlier toggles with camera/visibility and muted
    // rain near the character), so on-foot swimming keeps the rain.
    let sheltered = vehicle_sheltered;
    // Paused, in a menu or the map, or loading: no rain on the pad.
    let paused = !crate::vehicle::playing() || crate::mouselook::menu_or_paused().is_some();
    // Optional look-up boost: raises the level while looking up, never gates
    // rain off when looking level or down.
    let mode = rain_look_up();
    let pitch = if mode != 0 {
        let pitch = larp_gpu::dlssfg::look_pitch();
        if pitch.is_none() && !paused && !NO_PITCH_LOGGED.swap(true, Ordering::Relaxed) {
            tracing::info!("rain haptics: no camera pitch (no upscaler?), look-up boost inactive");
        }
        pitch
    } else {
        None
    };
    let was_up = LOOK_UP_ACTIVE.load(Ordering::Relaxed);
    let (level, up) = apply_look_up(level, mode, pitch, was_up);
    if LOOK_UP_ACTIVE.swap(up, Ordering::Relaxed) != up {
        tracing::info!(up, pitch, mode, "rain haptics: look-up boost");
    }
    // The title's collision world straight above the player: roofs, bridges,
    // ceilings and overhangs block the rain. An open vehicle is tested from
    // the rider; a closed vehicle's roof is handled by Rain in vehicles.
    let base = super::base();
    let roof_check = !paused && !sheltered && (!in_vehicle || open) && level > 0.0;
    let covered = if roof_check && base != 0 && strength > 0.0 {
        roof_cover(base, true)
    } else {
        if base != 0 && strength > 0.0 {
            let _ = roof_cover(base, false);
        }
        false
    };
    let raw_level = level;
    let level = if sheltered || paused || covered { 0.0 } else { level };
    // Log every change of the raw level (in twentieths) or of the gating
    // flags while the option is on, so a silent spell shows which gate did it.
    static SHOWN: AtomicU32 = AtomicU32::new(u32::MAX);
    let shown = (raw_level.clamp(0.0, 1.0) * 20.0).round() as u32;
    let flags = u32::from(sheltered)
        | (u32::from(paused) << 1)
        | (u32::from(covered) << 2)
        | (u32::from(in_vehicle) << 3)
        | (u32::from(open) << 4)
        | (u32::from(up) << 5);
    let key = shown | (flags << 8);
    if SHOWN.swap(key, Ordering::Relaxed) != key && rain_strength() > 0.0 {
        tracing::info!(
            raw_level,
            level,
            sheltered,
            covered,
            paused,
            in_vehicle,
            vehicle_class = ?class,
            open_vehicle = open,
            pitch = ?pitch,
            look_up = up,
            "rain haptics: rain on the pad"
        );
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

    #[test]
    fn look_up_boost_raises_level_without_gating() {
        // Off leaves the level alone at every pitch.
        assert_eq!(apply_look_up(0.5, 0, Some(60.0), false), (0.5, false));
        // Looking level/down keeps the rain playing (the old gate zeroed it).
        assert_eq!(apply_look_up(0.5, 1, Some(5.0), false), (0.5, false));
        assert_eq!(apply_look_up(0.5, 2, Some(-20.0), false), (0.5, false));
        // Above the threshold the level is boosted, never above 1.
        assert_eq!(apply_look_up(0.5, 1, Some(20.0), false), (0.75, true));
        assert_eq!(apply_look_up(0.25, 2, Some(45.0), false), (0.5, true));
        assert_eq!(apply_look_up(0.5, 2, Some(60.0), false), (1.0, true));
        // Hysteresis keeps the boost until 3 degrees below the threshold.
        assert_eq!(apply_look_up(0.5, 1, Some(13.0), true), (0.75, true));
        assert_eq!(apply_look_up(0.5, 1, Some(11.0), true), (0.5, false));
        // No camera pitch leaves the level unchanged.
        assert_eq!(apply_look_up(0.5, 2, None, false), (0.5, false));
    }
}
