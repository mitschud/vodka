//! Live overrides for the extra DualSense effect settings (`F10 -> DualSense`).
//!
//! The option getters read these overrides first; when unset they use their
//! own environment/default parsing. `larp_hle::settings` sets them at start
//! from settings.ini and whenever the F10 menu changes a value.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

/// Environment variable names of the options this table covers.
pub(super) const KEYS: &[&str] = &[
    "LARP_DS_GEAR_CLICK",
    "LARP_DS_GEAR_CLICK_STRENGTH",
    "LARP_DS_GEAR_PRESS_MS",
    "LARP_DS_GEAR_RELEASE_MS",
    "LARP_DS_GEAR_SNAP_MS",
    "LARP_DS_GEAR_VIB_MS",
    "LARP_DS_GEAR_CLICK_FREQ",
    "LARP_DS_GEAR_SUSPEND_MS",
    "LARP_DS_TRIGGER_RESISTANCE",
    "LARP_DS_TRIGGER_MAX",
    "LARP_DS_TRIGGER_VIBRATION",
    "LARP_DS_TRIGGER_LOG",
    "LARP_DS_CRASH_FLOOR",
    "LARP_DS_CRASH_CLASSIC",
    "LARP_DS_CRASH_COIL_AMP",
    "LARP_DS_CRASH_CLASSIC_GAIN",
    "LARP_DS_CRASH_FREQ_START",
    "LARP_DS_CRASH_FREQ_END",
    "LARP_DS_RUMBLE_GAIN",
    "LARP_DS_MIRROR_MOTORS",
    "LARP_DS_RUMBLE_SHAPE",
    "LARP_DS_GENTLE_RUMBLE",
    "LARP_DS_VEHICLE_MOTOR_MUTE",
    "LARP_DS_VEHICLE_MOTOR_FLOOR",
    "LARP_DS_VEHICLE_MOTOR_ATTEN",
    "LARP_DS_HAPTICS_VEHICLE_FLOOR",
    "LARP_DS_HAPTICS_VEHICLE_ATTEN",
    "LARP_DS_VEHICLE_SCALE",
    "LARP_DS_ONFOOT_MOTOR_FLOOR",
    "LARP_DS_ONFOOT_MOTOR_ATTEN",
    "LARP_HAPTICS_GAIN_DB",
    "LARP_HAPTICS_LOG",
    "LARP_DS_COIL_BASS",
    "LARP_DS_COIL_MOTOR_AMP",
    "LARP_DS_COIL_FREQ",
    "LARP_DS_GAIT_STEP",
    "LARP_DS_STEP_PULSE",
    "LARP_DS_SPRINT_PULSE",
    "LARP_DS_SPRINT_THRESH",
    "LARP_DS_STEP_FREQ",
    "LARP_DS_STEP_THRESH",
    "LARP_DS_STEP_SETTLE_MS",
    "LARP_DS_STEP_SETTLE_GAIN",
    "LARP_DS_STEP_STEREO",
    "LARP_DS_STEP_SWAP_LR",
    "LARP_DS_STEP_SYNC",
    "LARP_DS_SFX_STEP",
    "LARP_DS_SFX_DIAG",
    "LARP_DS_SFX_FLOOR",
    "LARP_DS_SFX_RATIO",
    "LARP_DS_FOOTSTEP_BOOST",
    "LARP_DS_FOOTSTEP_THRESH",
    "LARP_DS_RAIN",
    "LARP_DS_RAIN_IN_VEHICLE",
    "LARP_DS_RAIN_LOOK_UP",
    "LARP_DS_SPEAKER",
    "LARP_DS_RUMBLE_LOG",
    "LARP_DS_HAPTICS_PEAK_LOG",
];

const UNSET: u32 = u32::MAX;
static VALUES: [AtomicU32; KEYS.len()] = [const { AtomicU32::new(UNSET) }; KEYS.len()];
static INDEX: OnceLock<Vec<&'static str>> = OnceLock::new();

fn slot(key: &str) -> Option<usize> {
    let index = INDEX.get_or_init(|| KEYS.to_vec());
    index.iter().position(|k| *k == key)
}

/// Stores a live override (`None` clears it back to the environment/default).
pub(super) fn set(key: &str, value: Option<f64>) {
    let Some(i) = slot(key) else { return };
    let bits = match value {
        Some(v) if v.is_finite() => (v as f32).to_bits(),
        _ => UNSET,
    };
    VALUES[i].store(bits, Ordering::Relaxed);
}

fn raw(key: &str) -> Option<f32> {
    let i = slot(key)?;
    let bits = VALUES[i].load(Ordering::Relaxed);
    (bits != UNSET).then(|| f32::from_bits(bits))
}

/// A numeric override in f32.
pub(super) fn f32(key: &str) -> Option<f32> {
    raw(key)
}

/// An integer override (rounded to u64).
pub(super) fn u64(key: &str) -> Option<u64> {
    raw(key).map(|v| v.round() as u64)
}

/// A boolean override (non-zero is on).
pub(super) fn flag(key: &str) -> Option<bool> {
    raw(key).map(|v| v != 0.0)
}
