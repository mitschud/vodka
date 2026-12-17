//! Synth helpers for the DualSense effects ported from PR #3695 onto the
//! PS5-parity `dualsense` module: low-frequency coil bridge, animation-gait
//! footsteps, the hybrid crash effect and the SFX-Mix fallback detector.
//!
//! Everything here is environment-gated and defaults to off/neutral.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::LazyLock;

use super::env;
use super::live;

/// The title's PS5 actuator gain on the `PadHaptics` group (+20 dB): frames
/// captured on this path are already this much louder than the raw Xbox
/// ones the original tuning knobs were calibrated on.
pub(super) const TITLE_PS5_GAIN: f32 = 10.0;

// ---------------------------------------------------------------------------
// Shared state updated from the title / pad threads
// ---------------------------------------------------------------------------

/// The title's latest raw motor request max(low, high), 0..=1 (f32 bits):
/// the haptics player's coil bridge turns it into a low-frequency sine on the
/// voice coils (game-wide, independent of the motor path).
static COIL_MOTOR_DRIVE: AtomicU32 = AtomicU32::new(0);

/// Latest raw motor request max, 0..=1.
pub(super) fn coil_motor_drive() -> f32 {
    env::load_f32(&COIL_MOTOR_DRIVE)
}

// ---------------------------------------------------------------------------
// Haptics-player environment switches
// ---------------------------------------------------------------------------

/// `LARP_DS_COIL_BASS`: multiplier 0..=8 applied to each PadHaptics block's
/// raw peak to drive an added low-frequency sine on the actuator channels
/// (default 0 = off).
fn coil_bass() -> f32 {
    if let Some(v) = live::f32("LARP_DS_COIL_BASS") { return v.clamp(0.0, 8.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_COIL_BASS").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 8.0))
    });
    *VALUE
}

/// `LARP_DS_COIL_MOTOR_AMP`: multiplier 0..=2 applied to the title's latest
/// raw motor request (SetRumble max level) to drive the added low-frequency
/// sine on the actuator channels (default 0 = off).
fn coil_motor_amp() -> f32 {
    if let Some(v) = live::f32("LARP_DS_COIL_MOTOR_AMP") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_COIL_MOTOR_AMP").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 2.0))
    });
    *VALUE
}

/// `LARP_DS_COIL_FREQ`: frequency in Hz of the added low-frequency sine
/// (default 50, clamped 5..=120).
fn coil_freq() -> f32 {
    if let Some(v) = live::f32("LARP_DS_COIL_FREQ") { return v.clamp(5.0, 120.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_COIL_FREQ").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(50.0, |v| v.clamp(5.0, 120.0))
    });
    *VALUE
}

/// Amplitude target of the added low-frequency coil sine for one block:
/// the larger of the PadHaptics peak times `bass_mult` and the latest raw
/// motor request times `motor_amp`, capped at 0.8.
pub(super) fn coil_bass_target(input_peak: f32, bass_mult: f32, motor_level: f32, motor_amp: f32) -> f32 {
    (input_peak.max(0.0) * bass_mult)
        .max(motor_level.max(0.0) * motor_amp)
        .min(0.8)
}

/// `LARP_DS_STEP_PULSE`: synthetic step pulse walking/jogging amplitude.
fn step_pulse_amp() -> f32 {
    if let Some(v) = live::f32("LARP_DS_STEP_PULSE") { return v.clamp(0.0, 0.5); }
    static AMP: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_STEP_PULSE").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 0.5))
    });
    *AMP
}

/// `LARP_DS_SPRINT_PULSE`: synthetic step pulse amplitude while sprinting.
fn sprint_pulse_amp() -> f32 {
    if let Some(v) = live::f32("LARP_DS_SPRINT_PULSE") { return v.clamp(0.0, 0.5); }
    static AMP: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_SPRINT_PULSE").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 0.5))
    });
    *AMP
}

/// `LARP_DS_SPRINT_THRESH`: left-stick magnitude at/above which the sprint
/// step pulse amplitude is used (default 0.75).
fn sprint_thresh() -> f32 {
    if let Some(v) = live::f32("LARP_DS_SPRINT_THRESH") { return v.clamp(0.1, 1.0); }
    static THRESH: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_SPRINT_THRESH").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.75, |v| v.clamp(0.1, 1.0))
    });
    *THRESH
}

/// `LARP_DS_STEP_SETTLE_MS`: delay after stopping before the final settle
/// thump (default 150 ms).
fn step_settle_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_STEP_SETTLE_MS") { return v.min(1000); }
    static VALUE: LazyLock<u64> = LazyLock::new(|| {
        std::env::var("LARP_DS_STEP_SETTLE_MS")
            .ok()
            .and_then(|s| env::parse_u64(&s))
            .map_or(150, |v| v.min(1000))
    });
    *VALUE
}

/// `LARP_DS_STEP_SETTLE_GAIN`: amplitude of the settle thump relative to the
/// walking step pulse (default 0.65).
fn step_settle_gain() -> f32 {
    if let Some(v) = live::f32("LARP_DS_STEP_SETTLE_GAIN") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_STEP_SETTLE_GAIN").ok().as_deref())
            .filter(|v| *v >= 0.0)
            .map_or(0.65, |v| v.clamp(0.0, 2.0))
    });
    *VALUE
}

/// Step cadence (Hz) from the left-stick magnitude: 1.4 Hz slow walk to
/// 2.6 Hz full stick. Shared by the fallback cadence and the SFX onset gate.
pub(super) fn step_rate_hz(mag: f32, thresh: f32) -> f32 {
    let speed = ((mag - thresh) / (1.0 - thresh).max(1e-3)).clamp(0.0, 1.0);
    1.4 + 1.2 * speed
}

fn step_pulse_freq() -> f32 {
    if let Some(v) = live::f32("LARP_DS_STEP_FREQ") { return v.clamp(5.0, 120.0); }
    static FREQ: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_STEP_FREQ").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(50.0, |v| v.clamp(5.0, 120.0))
    });
    *FREQ
}

fn step_thresh() -> f32 {
    if let Some(v) = live::f32("LARP_DS_STEP_THRESH") { return v.clamp(0.05, 1.0); }
    static THRESH: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_STEP_THRESH").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.2, |v| v.clamp(0.05, 1.0))
    });
    *THRESH
}

/// One sample of the decaying footstep thump at `t` seconds into the step:
/// 4 ms attack then exponential decay (28 ms time constant), `freq` Hz sine,
/// peak `amp`.
pub(super) fn step_sample(t: f32, freq: f32, amp: f32) -> f32 {
    let attack = 0.004f32;
    let env = (t / attack).min(1.0) * (-t / 0.028).exp();
    (t * std::f32::consts::TAU * freq).sin() * env * amp
}

// Exact-sync onset detector (`LARP_DS_STEP_SYNC=1`): while walking/running on
// foot, a PadHaptics block peak above STEP_ONSET_FLOOR and STEP_ONSET_RATIO
// times the slow noise level marks an onset (the title's own footstep event);
// the sequence counter wakes the player to fire the synthetic step thump on
// that onset instead of the free-running cadence.
static STEP_SEQ: AtomicU64 = AtomicU64::new(0);
static STEP_NOISE: AtomicU32 = AtomicU32::new(0);
static STEP_LAST_BLOCK_MS: AtomicU64 = AtomicU64::new(0);
static STEP_LAST_ONSET_MS: AtomicU64 = AtomicU64::new(0);
const STEP_ONSET_FLOOR: f32 = 0.0015;
const STEP_ONSET_RATIO: f32 = 1.5;
const STEP_ONSET_GAP_MS: u64 = 280;

fn step_sync_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_STEP_SYNC") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_STEP_SYNC"));
    *ENABLED
}

pub(super) fn step_sync_seq() -> u64 {
    STEP_SEQ.load(Ordering::Relaxed)
}

/// Whether `peak` is a step onset against the slow `noise` level.
pub(super) fn onset_trigger(peak: f32, noise: f32) -> bool {
    peak.is_finite() && peak > STEP_ONSET_FLOOR && peak > noise * STEP_ONSET_RATIO
}

/// Called on the mixer thread for each `PadHaptics` block: logs quiet peaks
/// (`LARP_DS_HAPTICS_PEAK_LOG`) and, with `LARP_DS_STEP_SYNC=1`, detects
/// footstep onsets while walking on foot.
pub(super) fn note_haptics_block(peak: f32) {
    if peak_log_enabled() {
        static LAST_MS: AtomicU64 = AtomicU64::new(0);
        const PEAK_LOG_FLOOR: f32 = 0.004;
        const PEAK_LOG_COOLDOWN_MS: u64 = 50;
        let now = env::now_ms();
        if peak > PEAK_LOG_FLOOR
            && now.saturating_sub(LAST_MS.load(Ordering::Relaxed)) >= PEAK_LOG_COOLDOWN_MS
        {
            LAST_MS.store(now, Ordering::Relaxed);
            tracing::info!(peak, seat = ?crate::vehicle::seat(), "haptics peak");
        }
    }
    if step_sync_enabled()
        && step_pulse_amp() > 0.0
        && crate::vehicle::on_foot_gameplay()
        && super::super::walk_magnitude() >= step_thresh()
    {
        let now = env::now_ms();
        let last = STEP_LAST_BLOCK_MS.swap(now, Ordering::Relaxed);
        if last != 0 && now > last {
            let dt = (now - last).min(100) as f32;
            let raw_noise = env::load_f32(&STEP_NOISE);
            let noise = if raw_noise.is_finite() && raw_noise > 0.0 {
                raw_noise
            } else {
                0.0
            };
            if onset_trigger(peak, noise)
                && now.saturating_sub(STEP_LAST_ONSET_MS.load(Ordering::Relaxed)) >= STEP_ONSET_GAP_MS
            {
                STEP_LAST_ONSET_MS.store(now, Ordering::Relaxed);
                STEP_SEQ.fetch_add(1, Ordering::Relaxed);
                if peak_log_enabled() {
                    tracing::info!(peak, noise, "step sync onset");
                }
            }
            let alpha = (dt / 1500.0).min(1.0);
            let next = if noise <= 0.0 {
                peak
            } else {
                noise + (peak - noise) * alpha
            };
            env::store_f32(&STEP_NOISE, next);
        }
    }
}

/// On-foot boost for quiet PadHaptics blocks (`LARP_DS_FOOTSTEP_BOOST`, 1..=8,
/// default 1 = off; `LARP_DS_FOOTSTEP_THRESH` raw peak, default 0.08).
fn footstep_boost() -> f32 {
    if let Some(v) = live::f32("LARP_DS_FOOTSTEP_BOOST") { return v.clamp(1.0, 8.0); }
    static BOOST: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_FOOTSTEP_BOOST").ok().as_deref())
            .filter(|v| *v > 1.0)
            .map_or(1.0, |v| v.clamp(1.0, 8.0))
    });
    *BOOST
}

fn footstep_thresh() -> f32 {
    if let Some(v) = live::f32("LARP_DS_FOOTSTEP_THRESH") { return v.clamp(0.01, 1.0); }
    static THRESH: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_FOOTSTEP_THRESH").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.08, |v| v.clamp(0.01, 1.0))
    });
    *THRESH
}

/// `LARP_DS_HAPTICS_VEHICLE_FLOOR`: in-vehicle PadHaptics raw-peak floor.
fn vehicle_haptics_floor() -> f32 {
    if let Some(v) = live::f32("LARP_DS_HAPTICS_VEHICLE_FLOOR") { return v.clamp(0.0, 1.0); }
    static FLOOR: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_HAPTICS_VEHICLE_FLOOR").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 1.0))
    });
    *FLOOR
}

/// `LARP_DS_HAPTICS_VEHICLE_ATTEN`: multiplier 0..=1 for in-vehicle blocks
/// below the floor (default 1 = no change).
fn vehicle_haptics_atten() -> f32 {
    if let Some(v) = live::f32("LARP_DS_HAPTICS_VEHICLE_ATTEN") { return v.clamp(0.0, 1.0); }
    static ATTEN: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_HAPTICS_VEHICLE_ATTEN").ok().as_deref())
            .map_or(1.0, |v| v.clamp(0.0, 1.0))
    });
    *ATTEN
}

/// Soft in-vehicle attenuation for blocks quieter than `floor`: `atten` at
/// silence rising quadratically to 1 at the floor; 1 is no change.
pub(super) fn floor_atten(peak: f32, floor: f32, atten: f32) -> f32 {
    if floor > 0.0 && peak < floor {
        let t = (peak / floor).clamp(0.0, 1.0);
        (atten + (1.0 - atten) * t * t).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// `LARP_DS_VEHICLE_SCALE`: overall multiplier 0..=2 for the in-vehicle
/// voice-coil feedback (PadHaptics stream and the added coil sine); 1 =
/// untouched. Crash blasts, footsteps and classic motors are not scaled.
fn vehicle_haptics_scale() -> f32 {
    if let Some(v) = live::f32("LARP_DS_VEHICLE_SCALE") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_VEHICLE_SCALE").ok().as_deref())
            .unwrap_or(1.0)
            .clamp(0.0, 2.0)
    });
    *VALUE
}

/// `LARP_DS_SFX_STEP=1`: detect footstep onsets in the SFX Mix group (16ch
/// gameplay SFX) while on foot and moving. Default 0 = off.
pub(super) fn sfx_step_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_SFX_STEP") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_SFX_STEP"));
    *ENABLED
}

/// `LARP_DS_GAIT_STEP=1`: drive on-foot footsteps from the animation gait
/// channels instead of the audio SFX-Mix detector/oscillator.
pub(super) fn gait_step_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_GAIT_STEP") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_GAIT_STEP"));
    *ENABLED
}

/// `LARP_DS_STEP_STEREO=1`: pan synthetic footsteps to the foot's side
/// (left leg on the left coil, right leg on the right). Default off = both.
pub(super) fn step_stereo_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_STEP_STEREO") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_STEP_STEREO"));
    *ENABLED
}

/// `LARP_DS_STEP_SWAP_LR=1`: swap the leg/coil sides while stereo steps are on.
pub(super) fn step_swap_lr() -> bool {
    if let Some(v) = live::flag("LARP_DS_STEP_SWAP_LR") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_STEP_SWAP_LR"));
    *ENABLED
}

/// Map a gait channel (0 = `+0x0c4`, 1 = `+0x0d4`) to a coil side:
/// `-1` both, `0` left, `1` right.
pub(super) fn gait_step_side(channel: usize, stereo: bool, swap: bool) -> i8 {
    if !stereo {
        return -1;
    }
    let side = (channel & 1) as i8;
    if swap { side ^ 1 } else { side }
}

/// Next alternating side for the audio-SFX fallback (no leg channel there):
/// `-1` both when stereo is off, else left/right alternating.
pub(super) fn next_fallback_side(fallback: &mut i8, stereo: bool) -> i8 {
    if !stereo {
        return -1;
    }
    let side = *fallback;
    *fallback = side ^ 1;
    side
}

/// `LARP_DS_SFX_DIAG=1`: log every SFX Mix block for calibration.
pub(super) fn sfx_diag_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_SFX_DIAG") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_SFX_DIAG"));
    *ENABLED
}

fn sfx_floor() -> f32 {
    if let Some(v) = live::f32("LARP_DS_SFX_FLOOR") { return v.clamp(0.00001, 1.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_SFX_FLOOR").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0015, |v| v.clamp(0.00001, 1.0))
    });
    *VALUE
}

fn sfx_ratio() -> f32 {
    if let Some(v) = live::f32("LARP_DS_SFX_RATIO") { return v.clamp(1.05, 10.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_SFX_RATIO").ok().as_deref())
            .filter(|v| *v > 1.0)
            .map_or(1.6, |v| v.clamp(1.05, 10.0))
    });
    *VALUE
}

static SFX_NOISE: AtomicU32 = AtomicU32::new(0);
static SFX_LAST_BLOCK_MS: AtomicU64 = AtomicU64::new(0);
static SFX_LAST_ONSET_MS: AtomicU64 = AtomicU64::new(0);
static SFX_ONSETS: AtomicU64 = AtomicU64::new(0);

/// Milliseconds of the last detected SFX-Mix footstep onset, 0 if none yet.
pub(super) fn sfx_last_onset_ms() -> u64 {
    SFX_LAST_ONSET_MS.load(Ordering::Relaxed)
}

/// Total SFX-Mix footstep onsets detected so far.
pub(super) fn sfx_onset_count() -> u64 {
    SFX_ONSETS.load(Ordering::Relaxed)
}

/// Whether `feature` (SFX Mix RMS) is a footstep-like onset over the slow
/// `noise` level.
pub(super) fn sfx_trigger(feature: f32, noise: f32) -> bool {
    feature.is_finite() && feature > sfx_floor() && feature > noise * sfx_ratio()
}

/// Reports one SFX Mix analysis block from the mixer thread: optionally logs
/// it and, while on foot + moving, runs the cadence-gated footstep onset
/// detector that bumps `STEP_SEQ`.
pub(super) fn note_sfx_block(rms: f32, hf: f32, peak: f32) {
    let now = env::now_ms();
    let on_foot = crate::vehicle::on_foot_gameplay();
    let moving = on_foot && super::super::walk_magnitude() >= step_thresh();
    if sfx_diag_enabled() {
        tracing::info!(ms = now, rms, hf, peak, on_foot, moving, "sfx block");
    }
    if sfx_step_enabled()
        && moving
        && (step_pulse_amp() > 0.0 || sprint_pulse_amp() > 0.0)
    {
        let last = SFX_LAST_BLOCK_MS.swap(now, Ordering::Relaxed);
        if last != 0 && now > last {
            let dt = (now - last).min(100) as f32;
            let raw_noise = env::load_f32(&SFX_NOISE);
            let noise = if raw_noise.is_finite() && raw_noise > 0.0 {
                raw_noise
            } else {
                0.0
            };
            let mag = super::super::walk_magnitude();
            let expected_ms = 1000.0 / step_rate_hz(mag, step_thresh());
            let min_gap = (expected_ms * 0.75).clamp(240.0, 560.0) as u64;
            let last_onset = SFX_LAST_ONSET_MS.load(Ordering::Relaxed);
            let gap_ok = last_onset == 0 || now.saturating_sub(last_onset) >= min_gap;
            if sfx_trigger(rms, noise) && gap_ok {
                SFX_LAST_ONSET_MS.store(now, Ordering::Relaxed);
                SFX_ONSETS.fetch_add(1, Ordering::Relaxed);
                STEP_SEQ.fetch_add(1, Ordering::Relaxed);
                if sfx_diag_enabled() {
                    tracing::info!(rms, hf, noise, mag, expected_ms, "sfx step onset");
                }
            } else if sfx_diag_enabled() && sfx_trigger(rms, noise) {
                tracing::info!(rms, hf, noise, mag, expected_ms, "sfx step onset rejected by cadence gate");
            }
            let alpha = (dt / 1500.0).min(1.0);
            let next = if noise <= 0.0 {
                rms
            } else {
                noise + (rms - noise) * alpha
            };
            env::store_f32(&SFX_NOISE, next);
        }
    }
}

// ---------------------------------------------------------------------------
// Crash effect
// ---------------------------------------------------------------------------

/// `LARP_DS_CRASH_FLOOR`: raw motor level (fraction of full scale) that
/// counts as a crash spike; `off`/`none`/`false`/`0`/unset disables (default
/// 0 = off). Recommended 0.72.
fn crash_floor() -> f32 {
    if let Some(v) = live::f32("LARP_DS_CRASH_FLOOR") { return if v > 0.0 { v.clamp(0.1, 1.0) } else { 0.0 }; }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        parse_crash_floor(std::env::var("LARP_DS_CRASH_FLOOR").ok().as_deref())
    });
    *VALUE
}

pub(super) fn parse_crash_floor(raw: Option<&str>) -> f32 {
    let Some(raw) = raw else { return 0.0 };
    if env::off(raw) {
        return 0.0;
    }
    match raw.trim().parse::<f32>() {
        Ok(v) if v.is_finite() && v > 0.0 => v.clamp(0.1, 1.0),
        _ => 0.0,
    }
}

/// `LARP_DS_CRASH_CLASSIC=0`: disable the classic-motor half of the crash
/// rumble (default on: both motors at decaying crash strength).
fn crash_classic_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_CRASH_CLASSIC") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| {
        match std::env::var("LARP_DS_CRASH_CLASSIC") {
            Ok(raw) => !env::off(&raw),
            Err(_) => true,
        }
    });
    *ENABLED
}

/// `LARP_DS_CRASH_COIL_AMP`: pre-gain amplitude factor of the deep crash sine
/// on the voice coils (default 0.22).
fn crash_coil_amp() -> f32 {
    if let Some(v) = live::f32("LARP_DS_CRASH_COIL_AMP") { return v.clamp(0.0, 1.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_CRASH_COIL_AMP").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.22, |v| v.clamp(0.0, 1.0))
    });
    *VALUE
}

/// `LARP_DS_CRASH_CLASSIC_GAIN`: multiplier 0..=2 on the classic-motor half
/// of the crash hybrid (default 1.0).
fn crash_classic_gain() -> f32 {
    if let Some(v) = live::f32("LARP_DS_CRASH_CLASSIC_GAIN") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_CRASH_CLASSIC_GAIN").ok().as_deref())
            .unwrap_or(1.0)
            .clamp(0.0, 2.0)
    });
    *VALUE
}

const CRASH_WINDOW_MS: u64 = 160;
const CRASH_MAX_MS: u64 = 350;
const CRASH_ATTACK: f32 = 0.003;
const CRASH_COIL_DECAY: f32 = 0.09;
const CRASH_CLASSIC_DECAY: f32 = 0.12;
const CRASH_SWEEP_TAU: f32 = 0.05;

/// `LARP_DS_CRASH_FREQ_START` / `LARP_DS_CRASH_FREQ_END`: the voice-coil
/// crash sweep's start and end frequency in Hz (defaults 80 -> 36 Hz; clamped
/// 5..=200).
fn crash_freq_start() -> f32 {
    if let Some(v) = live::f32("LARP_DS_CRASH_FREQ_START") { if v > 0.0 { return v.clamp(5.0, 200.0); } }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_CRASH_FREQ_START").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(80.0, |v| v.clamp(5.0, 200.0))
    });
    *VALUE
}

fn crash_freq_end() -> f32 {
    if let Some(v) = live::f32("LARP_DS_CRASH_FREQ_END") { if v > 0.0 { return v.clamp(5.0, 200.0); } }
    static VALUE: LazyLock<f32> = LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_CRASH_FREQ_END").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(36.0, |v| v.clamp(5.0, 200.0))
    });
    *VALUE
}

static CRASH_START_MS: AtomicU64 = AtomicU64::new(0);
static CRASH_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static CRASH_AMP_BITS: AtomicU32 = AtomicU32::new(0);

/// Called from the title's SetRumble with its raw low/high motor levels:
/// updates the motor-drive source for the coil bridge and, for a crash-sized
/// spike, arms the deep crash rumble.
pub(super) fn note_rumble_levels(low: f32, high: f32) {
    if low.is_finite() && high.is_finite() {
        let drive = low.max(high).clamp(0.0, 1.0);
        env::store_f32(&COIL_MOTOR_DRIVE, drive);
    }
    let floor = crash_floor();
    if floor <= 0.0 {
        return;
    }
    let level = low.max(high).clamp(0.0, 1.0);
    if !level.is_finite() || level < floor {
        return;
    }
    let now = env::now_ms();
    let old_until = CRASH_UNTIL_MS.load(Ordering::Relaxed);
    if now >= old_until {
        CRASH_START_MS.store(now, Ordering::Relaxed);
        CRASH_AMP_BITS.store(level.to_bits(), Ordering::Relaxed);
        CRASH_UNTIL_MS.store(now + CRASH_WINDOW_MS, Ordering::Relaxed);
        tracing::info!(
            level_pct = level * 100.0,
            seat = ?crate::vehicle::seat(),
            classic = crash_classic_enabled(),
            "crash rumble: deep coil blast + classic motors"
        );
    } else {
        let start = CRASH_START_MS.load(Ordering::Relaxed);
        let until = old_until.max((now + CRASH_WINDOW_MS).min(start.saturating_add(CRASH_MAX_MS)));
        CRASH_UNTIL_MS.store(until, Ordering::Relaxed);
        let prev = env::load_f32(&CRASH_AMP_BITS);
        if level > prev {
            env::store_f32(&CRASH_AMP_BITS, level);
        }
    }
}

/// `(seconds_since_start, raw peak level)` while a crash rumble is armed.
pub(super) fn crash_state(now_ms: u64) -> Option<(f32, f32)> {
    if now_ms >= CRASH_UNTIL_MS.load(Ordering::Relaxed) {
        return None;
    }
    let start = CRASH_START_MS.load(Ordering::Relaxed);
    let t = now_ms.saturating_sub(start) as f32 / 1000.0;
    let amp = env::load_f32(&CRASH_AMP_BITS);
    (amp.is_finite() && amp > 0.0).then_some((t, amp))
}

/// Crash state on the shared millisecond clock, for the trigger vibration
/// half of the crash effect.
pub(super) fn crash_state_now() -> Option<(f32, f32)> {
    crash_state(env::now_ms())
}

/// Classic-motor half of an active crash: both motors at the crash strength
/// with a short attack and decay; `None` when inactive or disabled.
pub(super) fn crash_classic_speed() -> Option<u16> {
    if !crash_classic_enabled() {
        return None;
    }
    let (t, amp) = crash_state(env::now_ms())?;
    let env = (t / CRASH_ATTACK).min(1.0) * (-t / CRASH_CLASSIC_DECAY).exp();
    let v = (amp * env * crash_classic_gain()).clamp(0.0, 1.0);
    Some((v * f32::from(u16::MAX)).round() as u16)
}

/// One sample of the voice-coil deep crash blast at `t` seconds into the
/// crash: 3 ms attack, exponential decay, a sine sweeping from the start to
/// the end frequency, amplified by `gain`.
pub(super) fn crash_coil_sample(t: f32, amp: f32, gain: f32) -> f32 {
    let env = (t / CRASH_ATTACK).min(1.0) * (-t / CRASH_COIL_DECAY).exp();
    let f_start = crash_freq_start();
    let f_end = crash_freq_end();
    let phase = std::f32::consts::TAU
        * (f_end * t
            + (f_start - f_end) * CRASH_SWEEP_TAU * (1.0 - (-t / CRASH_SWEEP_TAU).exp()));
    (phase.sin() * env * amp * crash_coil_amp() * gain).clamp(-1.0, 1.0)
}

/// `LARP_DS_HAPTICS_PEAK_LOG=1`: log quiet-level PadHaptics peaks.
fn peak_log_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_HAPTICS_PEAK_LOG") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_HAPTICS_PEAK_LOG"));
    *ENABLED
}

/// The synthetic output gain for generated signals, from
/// `LARP_HAPTICS_GAIN_DB` (default 20 dB, matching the PS5 haptics gain the
/// title's PadHaptics group already gets on this path). Clamped to -24..=24.
pub(super) fn synth_gain() -> f32 {
    if let Some(db) = live::f32("LARP_HAPTICS_GAIN_DB") {
        return 10f32.powf(db.clamp(-24.0, 24.0) / 20.0);
    }
    static GAIN: LazyLock<f32> = LazyLock::new(|| {
        let db = env::parse_f32(std::env::var("LARP_HAPTICS_GAIN_DB").ok().as_deref())
            .map_or(20.0, |v| v.clamp(-24.0, 24.0));
        10f32.powf(db / 20.0)
    });
    *GAIN
}

/// One sample of the synthetic signals configured (used by the player loop).
pub(super) struct SynthEnv {
    pub(super) step_amp: f32,
    pub(super) sprint_amp: f32,
    pub(super) sprint_thresh: f32,
    pub(super) step_freq: f32,
    pub(super) step_thresh: f32,
    pub(super) settle_ms: u64,
    pub(super) settle_gain: f32,
    pub(super) bass_mult: f32,
    pub(super) motor_amp: f32,
    pub(super) bass_freq: f32,
    pub(super) gait_enabled: bool,
    pub(super) step_stereo: bool,
    pub(super) step_swap_lr: bool,
    pub(super) gain: f32,
}

impl SynthEnv {
    pub(super) fn load() -> Self {
        Self {
            step_amp: step_pulse_amp(),
            sprint_amp: sprint_pulse_amp(),
            sprint_thresh: sprint_thresh(),
            step_freq: step_pulse_freq(),
            step_thresh: step_thresh(),
            settle_ms: step_settle_ms(),
            settle_gain: step_settle_gain(),
            bass_mult: coil_bass(),
            motor_amp: coil_motor_amp(),
            bass_freq: coil_freq(),
            gait_enabled: gait_step_enabled(),
            step_stereo: step_stereo_enabled(),
            step_swap_lr: step_swap_lr(),
            gain: synth_gain(),
        }
    }
}

/// The block of per-player tunables used by the haptics output loop.
pub(super) struct PadGainEnv {
    pub(super) boost: f32,
    pub(super) thresh: f32,
    pub(super) floor: f32,
    pub(super) vehicle_scale: f32,
    pub(super) vehicle_atten: f32,
}

impl PadGainEnv {
    pub(super) fn load() -> Self {
        Self {
            boost: footstep_boost(),
            thresh: footstep_thresh(),
            floor: vehicle_haptics_floor(),
            vehicle_scale: vehicle_haptics_scale(),
            vehicle_atten: vehicle_haptics_atten(),
        }
    }

    pub(super) fn scale(&self, peak: f32, in_vehicle: bool) -> f32 {
        let (boost, thresh, floor) = if in_vehicle {
            (1.0, 0.0, self.floor)
        } else if self.boost > 1.0 {
            (self.boost, self.thresh, 0.0)
        } else {
            (1.0, 0.0, 0.0)
        };
        let extra = if boost > 1.0 && thresh > 0.0 && peak > 1e-6 && peak < thresh {
            1.0 + (boost - 1.0) * (thresh - peak) / thresh
        } else {
            1.0
        };
        let floor_factor = if floor > 0.0 && peak < floor {
            floor_atten(peak, floor, self.vehicle_atten)
        } else {
            1.0
        };
        (if in_vehicle { self.vehicle_scale } else { 1.0 }) * extra * floor_factor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onset_trigger_needs_a_rise_over_the_floor_and_noise() {
        assert!(!onset_trigger(0.0, 0.0));
        assert!(!onset_trigger(0.001, 0.0005));
        assert!(!onset_trigger(0.005, 0.005));
        assert!(onset_trigger(0.01, 0.004));
        assert!(onset_trigger(0.003, 0.001));
    }

    #[test]
    fn sfx_trigger_needs_floor_and_rise_over_noise() {
        assert!(!sfx_trigger(0.0, 0.0));
        assert!(!sfx_trigger(0.0005, 0.0));
        assert!(!sfx_trigger(0.01, 0.01));
        assert!(sfx_trigger(0.02, 0.01));
    }

    #[test]
    fn crash_floor_defaults_off_and_accepts_zero_as_off() {
        assert_eq!(parse_crash_floor(None), 0.0);
        assert_eq!(parse_crash_floor(Some("")), 0.0);
        assert_eq!(parse_crash_floor(Some("0")), 0.0);
        assert_eq!(parse_crash_floor(Some("off")), 0.0);
        assert_eq!(parse_crash_floor(Some("false")), 0.0);
        assert_eq!(parse_crash_floor(Some("garbage")), 0.0);
        assert_eq!(parse_crash_floor(Some("0.72")), 0.72);
        assert_eq!(parse_crash_floor(Some("0.01")), 0.1);
        assert_eq!(parse_crash_floor(Some("2")), 1.0);
    }

    #[test]
    fn crash_coil_sweep_attacks_decays_and_is_bounded() {
        let early = crash_coil_sample(0.01, 1.0, 10.0).abs();
        let late = crash_coil_sample(0.6, 1.0, 10.0).abs();
        assert!(early > 0.5, "{early}");
        assert!(late < 0.05, "{late}");
        for i in 0..4800 {
            let s = crash_coil_sample(i as f32 / 48000.0, 1.0, 10.0);
            assert!(s.abs() <= 1.0 && s.is_finite());
        }
    }

    #[test]
    fn coil_bass_target_uses_haptics_peak_or_motor_request() {
        assert_eq!(coil_bass_target(0.0, 2.0, 0.0, 0.9), 0.0);
        assert!((coil_bass_target(0.05, 2.0, 0.0, 0.9) - 0.1).abs() < 1e-6);
        assert!((coil_bass_target(0.0, 2.0, 0.5, 0.9) - 0.45).abs() < 1e-6);
        assert!((coil_bass_target(0.01, 2.0, 0.5, 0.9) - 0.45).abs() < 1e-6);
        assert_eq!(coil_bass_target(1.0, 4.0, 0.0, 0.0), 0.8);
    }

    #[test]
    fn gait_step_side_pans_or_stays_centered() {
        assert_eq!(gait_step_side(0, false, false), -1);
        assert_eq!(gait_step_side(1, false, true), -1);
        assert_eq!(gait_step_side(0, true, false), 0);
        assert_eq!(gait_step_side(1, true, false), 1);
        assert_eq!(gait_step_side(0, true, true), 1);
        assert_eq!(gait_step_side(1, true, true), 0);
        let mut fallback = 0;
        assert_eq!(next_fallback_side(&mut fallback, false), -1);
        assert_eq!(fallback, 0);
        assert_eq!(next_fallback_side(&mut fallback, true), 0);
        assert_eq!(next_fallback_side(&mut fallback, true), 1);
        assert_eq!(next_fallback_side(&mut fallback, true), 0);
    }

    #[test]
    fn step_pulse_is_a_decaying_low_frequency_thump() {
        assert_eq!(step_sample(0.0, 50.0, 0.1), 0.0);
        let peak = (0..100)
            .map(|i| step_sample(i as f32 * 0.001, 50.0, 0.1).abs())
            .fold(0.0f32, f32::max);
        assert!(peak > 0.03 && peak <= 0.1, "{peak}");
        let window_peak = |lo: f32, hi: f32| {
            let mut m = 0.0f32;
            let mut t = lo;
            while t < hi {
                m = m.max(step_sample(t, 50.0, 0.1).abs());
                t += 0.0002;
            }
            m
        };
        assert!(window_peak(0.004, 0.014) > window_peak(0.055, 0.065));
    }

    #[test]
    fn floor_attenuation_is_soft_and_bounded() {
        assert_eq!(floor_atten(0.0, 0.06, 0.3), 0.3);
        assert!((floor_atten(0.03, 0.06, 0.3) - 0.475).abs() < 1e-6);
        assert_eq!(floor_atten(0.06, 0.06, 0.3), 1.0);
        assert_eq!(floor_atten(0.02, 0.0, 0.3), 1.0);
    }
}
