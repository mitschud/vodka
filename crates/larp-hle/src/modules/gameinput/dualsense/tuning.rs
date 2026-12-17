//! DualSense motor rumble tuning (`LARP_DS_RUMBLE_GAIN`,
//! `LARP_DS_MIRROR_MOTORS`, `LARP_DS_RUMBLE_SHAPE`) and the in-vehicle /
//! on-foot motor gates, applied to the PS5 motor levels before the report.
//!
//! Light surface effects such as walking through grass leave the heavy
//! (low-frequency) motor at 0 (e.g. `(0, 2559)`), which feels faint on
//! DualSense. `LARP_DS_RUMBLE_GAIN` (clamped to `1..=8`, default `1`) scales
//! both motors, and `LARP_DS_MIRROR_MOTORS=1` (default `0`) mirrors the light
//! motor onto the heavy motor (`low = low.max(high)`).
//!
//! `LARP_DS_RUMBLE_SHAPE=1` (default `0`) replaces the linear gain with a
//! shaped curve: light cues still get the boost (capped), the mid band that
//! carries the engine/acceleration pulses is damped, and large spikes
//! (collisions) still reach full force.
//!
//! Ported from the native DualSense effects stack (PR #3695), now applied on
//! the PS5-parity `dualsense` output path.

use std::sync::OnceLock;
use super::live;

use super::env;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DualSenseRumbleTuning {
    pub(super) gain: f32,
    pub(super) mirror_motors: bool,
    pub(super) shaped: bool,
}

impl Default for DualSenseRumbleTuning {
    fn default() -> Self {
        Self {
            gain: 1.0,
            mirror_motors: false,
            shaped: false,
        }
    }
}

/// Shaped motor response on the normalised level `x` (0..1) with the boost
/// `gain`. Continuous and monotonic: light cues at 4% land near 20% (the
/// frontier #1087 grass level), levels around 20–52% stay below half scale,
/// and from 70% up the motors run at full force as the linear gain did.
pub(super) fn shape_level(x: f32, gain: f32) -> f32 {
    const LOW: f32 = 0.10;
    const LOW_CAP: f32 = 0.20;
    const HIGH: f32 = 0.60;
    const FULL: f32 = 0.70;
    const MID_SLOPE: f32 = 0.5;
    let x = if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
    // Match the low-band value at x = LOW so the curve is continuous for
    // every gain (gain 5 saturates LOW_CAP; gain 1 gives min(0.1*gain, 0.2)).
    let low_end = (LOW * gain).min(LOW_CAP);
    let mid_end = low_end + (HIGH - LOW) * MID_SLOPE;
    if x < LOW {
        (x * gain).min(LOW_CAP)
    } else if x < HIGH {
        low_end + (x - LOW) * MID_SLOPE
    } else if x < FULL {
        mid_end + (x - HIGH) * (1.0 - mid_end) / (FULL - HIGH)
    } else {
        1.0
    }
}

/// Whether the larger of the two raw motor levels is below the floor `floor`
/// (0..1 of full scale; 0 disables the gate).
fn below_floor(low: u16, high: u16, floor: f32) -> bool {
    floor > 0.0 && f32::from(low.max(high)) / f32::from(u16::MAX) < floor
}

/// `LARP_DS_VEHICLE_MOTOR_FLOOR`: in-vehicle motor hum floor (fraction 0..1,
/// default 0 = off): below it levels are attenuated by
/// `LARP_DS_VEHICLE_MOTOR_ATTEN`, above it they pass unchanged.
fn vehicle_motor_floor() -> f32 {
    if let Some(v) = live::f32("LARP_DS_VEHICLE_MOTOR_FLOOR") { return v.clamp(0.0, 1.0); }
    static FLOOR: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_VEHICLE_MOTOR_FLOOR").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 1.0))
    });
    *FLOOR
}

/// `LARP_DS_VEHICLE_MOTOR_MUTE=1`: mute all classic motor rumble while in a
/// vehicle (default off), leaving the voice-coil PadHaptics feedback only.
fn vehicle_motor_muted() -> bool {
    if let Some(v) = live::flag("LARP_DS_VEHICLE_MOTOR_MUTE") { return v; }
    static MUTED: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| env::flag("LARP_DS_VEHICLE_MOTOR_MUTE"));
    *MUTED
}

/// `LARP_DS_ONFOOT_MOTOR_FLOOR`: raw motor floor 0..1 for on-foot /
/// non-vehicular classic rumble (default 0 = off): reports below it are muted
/// so only strong effects (impacts, weapons, collisions) keep classic motors.
fn onfoot_motor_floor() -> f32 {
    if let Some(v) = live::f32("LARP_DS_ONFOOT_MOTOR_FLOOR") { return v.clamp(0.0, 1.0); }
    static FLOOR: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_ONFOOT_MOTOR_FLOOR").ok().as_deref())
            .filter(|v| *v > 0.0)
            .map_or(0.0, |v| v.clamp(0.0, 1.0))
    });
    *FLOOR
}

/// `LARP_DS_ONFOOT_MOTOR_ATTEN`: multiplier 0..=1 for on-foot classic motors
/// above the floor (default 1 = no change).
fn onfoot_motor_atten() -> f32 {
    if let Some(v) = live::f32("LARP_DS_ONFOOT_MOTOR_ATTEN") { return v.clamp(0.0, 1.0); }
    static ATTEN: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_ONFOOT_MOTOR_ATTEN").ok().as_deref())
            .map_or(1.0, |v| v.clamp(0.0, 1.0))
    });
    *ATTEN
}

/// `LARP_DS_VEHICLE_MOTOR_ATTEN`: multiplier 0..=1 applied to in-vehicle
/// motor levels below the floor (default 1 = no change).
fn vehicle_motor_atten() -> f32 {
    if let Some(v) = live::f32("LARP_DS_VEHICLE_MOTOR_ATTEN") { return v.clamp(0.0, 1.0); }
    static ATTEN: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| {
        env::parse_f32(std::env::var("LARP_DS_VEHICLE_MOTOR_ATTEN").ok().as_deref())
            .map_or(1.0, |v| v.clamp(0.0, 1.0))
    });
    *ATTEN
}

impl DualSenseRumbleTuning {
    pub(super) fn parse_gain(raw: Option<&str>) -> f32 {
        env::parse_f32(raw)
            .filter(|v| *v > 0.0)
            .map_or(1.0, |v| v.clamp(1.0, 8.0))
    }

    pub(super) fn parse_mirror_motors(raw: Option<&str>) -> bool {
        raw.is_some_and(|s| {
            matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "1" | "on" | "true" | "yes"
            )
        })
    }

    pub(super) fn parse_shaped(raw: Option<&str>) -> bool {
        Self::parse_mirror_motors(raw)
    }

    pub(super) fn current() -> Self {
        let gain = live::f32("LARP_DS_RUMBLE_GAIN")
            .map_or_else(|| Self::parse_gain(std::env::var("LARP_DS_RUMBLE_GAIN").ok().as_deref()), |v| v.clamp(1.0, 8.0));
        let mirror_motors = live::flag("LARP_DS_MIRROR_MOTORS").unwrap_or_else(|| {
            Self::parse_mirror_motors(std::env::var("LARP_DS_MIRROR_MOTORS").ok().as_deref())
        });
        let shaped = live::flag("LARP_DS_RUMBLE_SHAPE").unwrap_or_else(|| {
            Self::parse_shaped(std::env::var("LARP_DS_RUMBLE_SHAPE").ok().as_deref())
        });
        let tuning = Self { gain, mirror_motors, shaped };
        static LOGGED: OnceLock<()> = OnceLock::new();
        if tuning != Self::default() && LOGGED.set(()).is_ok() {
            tracing::info!(
                gain = tuning.gain,
                mirror_motors = tuning.mirror_motors,
                shaped = tuning.shaped,
                "dualsense rumble: applying motor tuning (LARP_DS_RUMBLE_GAIN / LARP_DS_MIRROR_MOTORS / LARP_DS_RUMBLE_SHAPE)"
            );
        }
        tuning
    }

    pub(super) fn apply(self, low: u16, high: u16) -> (u16, u16) {
        if low == 0 && high == 0 {
            return (0, 0);
        }
        // Vehicle motor mute (`LARP_DS_VEHICLE_MOTOR_MUTE=1`): in a vehicle
        // the classic motors send nothing, leaving the driving feedback to the
        // voice-coil PadHaptics path only.
        let in_vehicle = crate::vehicle::seat() != crate::vehicle::Seat::None;
        if vehicle_motor_muted() && in_vehicle {
            return (0, 0);
        }
        // On-foot / non-driving classic gate: below the floor the classic
        // motors are muted; stronger effects pass at LARP_DS_ONFOOT_MOTOR_ATTEN.
        if !in_vehicle && below_floor(low, high, onfoot_motor_floor()) {
            return (0, 0);
        }
        // In-vehicle low-level attenuation.
        let (low, high) = if below_floor(low, high, vehicle_motor_floor()) && in_vehicle {
            let atten = vehicle_motor_atten();
            (
                (f32::from(low) * atten).round().clamp(0.0, f32::from(u16::MAX)) as u16,
                (f32::from(high) * atten).round().clamp(0.0, f32::from(u16::MAX)) as u16,
            )
        } else {
            (low, high)
        };
        let scale = |v: u16| -> u16 {
            if v == 0 {
                return 0;
            }
            if self.shaped {
                let x = f32::from(v) / f32::from(u16::MAX);
                let y = shape_level(x, self.gain).clamp(0.0, 1.0);
                return (y * f32::from(u16::MAX)).round().clamp(0.0, f32::from(u16::MAX)) as u16;
            }
            (f32::from(v) * self.gain)
                .round()
                .clamp(0.0, f32::from(u16::MAX)) as u16
        };
        let mut low = scale(low);
        let high = scale(high);
        if self.mirror_motors {
            low = low.max(high);
        }
        if !in_vehicle && onfoot_motor_atten() < 1.0 {
            let atten = onfoot_motor_atten();
            let scale_out = |v: u16| -> u16 {
                (f32::from(v) * atten).round().clamp(0.0, f32::from(u16::MAX)) as u16
            };
            return (scale_out(low), scale_out(high));
        }
        (low, high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_is_continuous_and_bounded() {
        for gain in [1.0f32, 2.0, 5.0, 8.0] {
            let mut prev = shape_level(0.0, gain);
            for i in 1..=1000 {
                let x = i as f32 / 1000.0;
                let y = shape_level(x, gain);
                assert!((0.0..=1.0).contains(&y));
                assert!(y + 0.01 >= prev, "not monotonic at {x}: {prev} -> {y}");
                prev = y;
            }
            assert_eq!(shape_level(1.0, gain), 1.0);
        }
        assert_eq!(shape_level(f32::NAN, 5.0), 0.0);
    }

    #[test]
    fn tuning_scales_mirrors_and_shapes() {
        let linear = DualSenseRumbleTuning {
            gain: 5.6,
            mirror_motors: true,
            shaped: false,
        };
        assert_eq!(linear.apply(0, 2559), (14330, 14330));
        assert_eq!(linear.apply(0, 0), (0, 0));
        let shaped = DualSenseRumbleTuning {
            gain: 5.0,
            mirror_motors: false,
            shaped: true,
        };
        let (low, high) = shaped.apply(0, 1020);
        assert_eq!(low, 0);
        let expected = (shape_level(1020.0 / 65535.0, 5.0) * 65535.0).round() as u16;
        assert_eq!(high, expected);
        let (low, high) = shaped.apply(65535, 0);
        assert_eq!((low, high), (65535, 0));
    }

    #[test]
    fn env_parsing_is_clamped() {
        assert_eq!(DualSenseRumbleTuning::parse_gain(None), 1.0);
        assert_eq!(DualSenseRumbleTuning::parse_gain(Some("5.6")), 5.6);
        assert_eq!(DualSenseRumbleTuning::parse_gain(Some("99")), 8.0);
        assert_eq!(DualSenseRumbleTuning::parse_gain(Some("0.05")), 1.0);
        assert_eq!(DualSenseRumbleTuning::parse_gain(Some("garbage")), 1.0);
        assert!(DualSenseRumbleTuning::parse_mirror_motors(Some("on")));
        assert!(DualSenseRumbleTuning::parse_shaped(Some("true")));
        assert!(!DualSenseRumbleTuning::parse_shaped(Some("0")));
    }
}
