//! Trigger edits and the gear-shift click, ported from PR #3695 onto the
//! PS5-parity `dualsense` output path.
//!
//! - Resistance/vibration scaling (`LARP_DS_TRIGGER_RESISTANCE`,
//!   `LARP_DS_TRIGGER_VIBRATION`, `LARP_DS_TRIGGER_MAX`) edits the title's
//!   encoded 11-byte trigger effects before the intensity scale.
//! - `LARP_DS_GEAR_CLICK=1` plays a short release/click sequence per trigger
//!   when the vehicle notch hook sees the current gear (handling component
//!   C10 +0xd4) change in the player's car.
//! - The hybrid crash effect's trigger vibration (`super::synth::crash_state_now`)
//!   overlays both triggers for the first 120 ms of a crash.

use std::sync::LazyLock;
use super::live;

use super::env;
use super::{Title, trigger::{self, Trigger}};

// ---------------------------------------------------------------------------
// Trigger effect editing
// ---------------------------------------------------------------------------

fn env_float_or_off(name: &str, default: f32, min: f32, max: f32) -> f32 {
    match std::env::var(name) {
        Ok(raw) => {
            if env::off(&raw) {
                0.0
            } else {
                env::parse_f32(Some(&raw))
                    .map_or(default, |v| v.clamp(min, max))
            }
        }
        Err(_) => default,
    }
}

fn env_u64(name: &str, default: u64, min: u64, max: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| env::parse_u64(&s))
        .map_or(default, |v| v.clamp(min, max))
}

fn env_u8(name: &str, default: u8, min: u8, max: u8) -> u8 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .map_or(default, |v| v.clamp(min, max))
}

/// `LARP_DS_TRIGGER_RESISTANCE`: scales resistance kinds `0x21` and `0x25`;
/// `off`/`0` removes them, 1 = untouched, up to 2. Default 1.
fn trigger_resistance_scale() -> f32 {
    if let Some(v) = live::f32("LARP_DS_TRIGGER_RESISTANCE") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> =
        LazyLock::new(|| env_float_or_off("LARP_DS_TRIGGER_RESISTANCE", 1.0, 0.0, 2.0));
    *VALUE
}

/// `LARP_DS_TRIGGER_MAX`: hard ceiling 1..=8 for scaled trigger strengths
/// (default 8).
fn trigger_max_strength() -> u8 {
    if let Some(v) = live::u64("LARP_DS_TRIGGER_MAX") { return v.clamp(1, 8) as u8; }
    static VALUE: LazyLock<u8> =
        LazyLock::new(|| env_u8("LARP_DS_TRIGGER_MAX", 8, 1, 8));
    *VALUE
}

/// `LARP_DS_TRIGGER_VIBRATION`: scales vibration kind `0x26`, 0 = off,
/// default 1.
fn trigger_vibration_scale() -> f32 {
    if let Some(v) = live::f32("LARP_DS_TRIGGER_VIBRATION") { return v.clamp(0.0, 2.0); }
    static VALUE: LazyLock<f32> =
        LazyLock::new(|| env_float_or_off("LARP_DS_TRIGGER_VIBRATION", 1.0, 0.0, 2.0));
    *VALUE
}

/// Edits an encoded 11-byte DualSense trigger payload with independent
/// resistance and vibration scales (`LARP_DS_TRIGGER_RESISTANCE`,
/// `LARP_DS_TRIGGER_VIBRATION`; 0 disables that class, >1 strengthens it,
/// clamped to `max_strength` 1..=8). Resistance kinds are `0x21` Feedback and
/// `0x25` Weapon (byte 3 strength); vibration is `0x26` (per-zone amplitudes).
/// Returns `[0; 11]` when every active zone is scaled away so the caller's
/// release/transition logic clears the trigger. Off/unknown payloads are
/// returned unchanged.
pub(super) fn edit_effect(
    mut effect: [u8; 11],
    resistance: f32,
    max_strength: u8,
    vibration: f32,
) -> [u8; 11] {
    let max_strength = max_strength.clamp(1, 8);
    let scale = match effect[0] {
        0x21 | 0x25 => resistance,
        0x26 => vibration,
        _ => return effect,
    };
    if !scale.is_finite() || scale <= 0.0 {
        return [0u8; 11];
    }
    let scaled = |s: u8| -> u8 {
        ((f32::from(s.clamp(1, 8)) * scale).round() as i32)
            .clamp(1, i32::from(max_strength)) as u8
    };
    match effect[0] {
        0x21 | 0x26 => {
            let active = u16::from_le_bytes([effect[1], effect[2]]);
            let packed = u32::from_le_bytes([effect[3], effect[4], effect[5], effect[6]]);
            let mut out = 0u32;
            for zone in 0..10 {
                if active & (1u16 << zone) != 0 {
                    let s = (((packed >> (3 * zone)) & 7) as u8) + 1;
                    let next = scaled(s);
                    out |= u32::from(next.saturating_sub(1) & 7) << (3 * zone);
                }
            }
            effect[3..7].copy_from_slice(&out.to_le_bytes());
        }
        0x25 => {
            let s = (effect[3] & 7) + 1;
            effect[3] = scaled(s).saturating_sub(1) & 7;
        }
        _ => {}
    }
    effect
}

/// Applies the resistance/vibration edits to the title's encoded effects.
pub(super) fn edit_title(mut title: Title) -> Title {
    let (res, max_strength, vib) =
        (trigger_resistance_scale(), trigger_max_strength(), trigger_vibration_scale());
    if res == 1.0 && vib == 1.0 && max_strength == 8 {
        return title;
    }
    title.left = edit_effect(title.left, res, max_strength, vib);
    title.right = edit_effect(title.right, res, max_strength, vib);
    title
}

// ---------------------------------------------------------------------------
// Gear-shift click
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct GearClick {
    start: u64,
    effect: Trigger,
}
static GEAR_CLICK: std::sync::Mutex<Option<GearClick>> = std::sync::Mutex::new(None);
static GEAR_CLICK_EDGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static GEAR_CLICK_LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const GEAR_RELEASE_MS: u64 = 70;
const GEAR_SNAP_MS: u64 = 45;
const GEAR_VIB_MS: u64 = 65;
const GEAR_CLICK_COOLDOWN_MS: u64 = 150;
const GEAR_SUSPEND_MS: u64 = 0;

fn trigger_log_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_TRIGGER_LOG") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_TRIGGER_LOG"));
    *ENABLED
}

fn gear_click_enabled() -> bool {
    if let Some(v) = live::flag("LARP_DS_GEAR_CLICK") { return v; }
    static ENABLED: LazyLock<bool> = LazyLock::new(|| env::flag("LARP_DS_GEAR_CLICK"));
    *ENABLED
}

fn gear_click_strength() -> u8 {
    if let Some(v) = live::u64("LARP_DS_GEAR_CLICK_STRENGTH") { return v.clamp(1, 8) as u8; }
    static VALUE: LazyLock<u8> =
        LazyLock::new(|| env_u8("LARP_DS_GEAR_CLICK_STRENGTH", 8, 1, 8));
    *VALUE
}

fn gear_release_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_GEAR_RELEASE_MS") { return v.min(500); }
    static VALUE: LazyLock<u64> =
        LazyLock::new(|| env_u64("LARP_DS_GEAR_RELEASE_MS", GEAR_RELEASE_MS, 0, 500));
    *VALUE
}

/// `LARP_DS_GEAR_PRESS_MS`: preload resistance before the release when the
/// trigger already carries a title effect (default 25 ms, 0..=200).
fn gear_press_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_GEAR_PRESS_MS") { return v.min(200); }
    static VALUE: LazyLock<u64> =
        LazyLock::new(|| env_u64("LARP_DS_GEAR_PRESS_MS", 25, 0, 200));
    *VALUE
}

fn gear_snap_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_GEAR_SNAP_MS") { return v.min(300); }
    static VALUE: LazyLock<u64> =
        LazyLock::new(|| env_u64("LARP_DS_GEAR_SNAP_MS", GEAR_SNAP_MS, 0, 300));
    *VALUE
}

fn gear_vib_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_GEAR_VIB_MS") { return v.min(300); }
    static VALUE: LazyLock<u64> =
        LazyLock::new(|| env_u64("LARP_DS_GEAR_VIB_MS", GEAR_VIB_MS, 0, 300));
    *VALUE
}

/// `LARP_DS_GEAR_CLICK_FREQ`: frequency (Hz) of the trigger vibration click
/// (default 60, clamped 20..=120).
fn gear_click_freq() -> u8 {
    if let Some(v) = live::u64("LARP_DS_GEAR_CLICK_FREQ") { return v.clamp(20, 120) as u8; }
    static VALUE: LazyLock<u8> =
        LazyLock::new(|| env_u8("LARP_DS_GEAR_CLICK_FREQ", 60, 20, 120));
    *VALUE
}

fn gear_suspend_ms() -> u64 {
    if let Some(v) = live::u64("LARP_DS_GEAR_SUSPEND_MS") { return v.min(500); }
    static VALUE: LazyLock<u64> =
        LazyLock::new(|| env_u64("LARP_DS_GEAR_SUSPEND_MS", GEAR_SUSPEND_MS, 0, 500));
    *VALUE
}

/// One heavy trigger click: the Weapon snap (0x25) from zone 2 to the end at
/// `LARP_DS_GEAR_CLICK_STRENGTH` (default 8). Not routed through the title's
/// trigger strength so softening the title's resistance does not soften it.
fn gear_click_effect() -> Trigger {
    Trigger::Weapon {
        start: 2,
        end: 8,
        strength: gear_click_strength(),
    }
}

/// The vibration half of the gear click: a short full-strength trigger
/// vibration pulse (0x26, all zones).
fn gear_vibe_effect() -> Trigger {
    Trigger::Vibration {
        position: 0,
        amplitude: gear_click_strength(),
        frequency: gear_click_freq(),
    }
}

/// Preload resistance for a trigger that already carries a title effect: a
/// full-strength feedback wall followed by the release reads as a click at
/// any trigger position (including a held R2 past its throttle threshold).
fn gear_press_effect() -> Trigger {
    Trigger::Feedback {
        position: 0,
        strength: gear_click_strength(),
    }
}

fn trigger_has_effect(t: &[u8; 11]) -> bool {
    t[0] != 0 && t[0] != 0x05
}

/// The phase of the gear snap: `Some(effect)` overrides that trigger, `None`
/// lets the title's effect (or nothing) resume.
fn gear_click_phase(click: &GearClick, now: u64, title_effect: bool) -> Option<Trigger> {
    if now < click.start {
        return None;
    }
    let elapsed = now - click.start;
    let release = gear_release_ms();
    let vib_ms = gear_vib_ms();
    if title_effect {
        let press = gear_press_ms();
        if elapsed < press {
            Some(gear_press_effect())
        } else if elapsed < press + release {
            Some(Trigger::Off)
        } else if elapsed < press + release + vib_ms {
            Some(gear_vibe_effect())
        } else {
            None
        }
    } else {
        let snap_ms = gear_snap_ms();
        if elapsed < release {
            Some(Trigger::Off)
        } else if elapsed < release + snap_ms {
            Some(click.effect)
        } else if elapsed < release + snap_ms + vib_ms {
            Some(gear_vibe_effect())
        } else if elapsed < release + snap_ms + vib_ms + gear_suspend_ms() {
            Some(Trigger::Off)
        } else {
            None
        }
    }
}

fn enc(effect: Trigger) -> [u8; 11] {
    trigger::encode(effect).unwrap_or(trigger::OFF)
}

/// Starts a click for a new gear-word edge, when enabled and in a vehicle.
fn gear_click_on_edge(now: u64, left_effect: bool, right_effect: bool) {
    let edge = super::notch::gear_edge_ms();
    if edge == 0 || GEAR_CLICK_EDGE.swap(edge, std::sync::atomic::Ordering::Relaxed) == edge {
        return;
    }
    if now.saturating_sub(GEAR_CLICK_LAST.load(std::sync::atomic::Ordering::Relaxed))
        < GEAR_CLICK_COOLDOWN_MS
        || !super::notch::in_player_vehicle(now)
    {
        return;
    }
    GEAR_CLICK_LAST.store(now, std::sync::atomic::Ordering::Relaxed);
    *GEAR_CLICK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(GearClick {
        start: now,
        effect: gear_click_effect(),
    });
    let (prev_gear, gear) = super::notch::gear_change();
    tracing::info!(
        prev_gear,
        gear,
        left_threshold = left_effect,
        right_threshold = right_effect,
        "gear snap: heavy trigger click"
    );
}

fn log_title(title: Title) -> Title {
    if trigger_log_enabled() {
        use std::sync::Mutex;
        static LAST: Mutex<Option<Title>> = Mutex::new(None);
        let mut guard = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if *guard != Some(title) {
            tracing::info!(left = ?title.left, right = ?title.right, "adaptive trigger effect");
            *guard = Some(title);
        }
    }
    title
}

/// Applies the gear-shift click and the crash trigger vibration over the
/// title's trigger effects, after the intensity scale.
pub(super) fn overlay(mut title: Title, now: u64, feedback_enabled: bool) -> Title {
    if !feedback_enabled {
        return title;
    }
    if gear_click_enabled() {
        let left_effect = trigger_has_effect(&title.left);
        let right_effect = trigger_has_effect(&title.right);
        gear_click_on_edge(now, left_effect, right_effect);
        let click = *GEAR_CLICK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(click) = click {
            let left = gear_click_phase(&click, now, left_effect);
            let right = gear_click_phase(&click, now, right_effect);
            if left.is_some() || right.is_some() {
                if let Some(effect) = left {
                    title.left = enc(effect);
                }
                if let Some(effect) = right {
                    title.right = enc(effect);
                }
                return log_title(title);
            }
        }
    }
    // Crash hybrid: the triggers vibrate for the first ~0.12 s of a crash
    // (full-strength 0x26 pulse decaying with the crash envelope); the gear
    // click takes priority.
    if let Some((t, amp)) = super::synth::crash_state_now()
        && t <= 0.12
    {
        let decay = (-t / 0.045f32).exp();
        let amplitude = ((amp * decay * 8.0).round() as i32).clamp(1, 8) as u8;
        let effect = enc(Trigger::Vibration {
            position: 0,
            amplitude,
            frequency: 70,
        });
        title.left = effect;
        title.right = effect;
        return log_title(title);
    }
    log_title(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_effect_softens_resistance_and_vibration_independently() {
        let feedback = enc(Trigger::Feedback { position: 0, strength: 8 });
        let half = edit_effect(feedback, 0.5, 8, 1.0);
        assert_eq!(half[0], 0x21);
        let force = u32::from_le_bytes(half[3..7].try_into().unwrap());
        assert_eq!(force & 7, 3);
        let capped = edit_effect(feedback, 2.0, 4, 1.0);
        let force = u32::from_le_bytes(capped[3..7].try_into().unwrap());
        assert_eq!(force & 7, 3);
        assert_eq!(edit_effect(feedback, 0.0, 8, 1.0), [0u8; 11]);
        let weapon = enc(Trigger::Weapon { start: 2, end: 8, strength: 8 });
        let w = edit_effect(weapon, 0.5, 8, 1.0);
        assert_eq!(w[0], 0x25);
        assert_eq!((w[3] & 7) + 1, 4);
        let vib = enc(Trigger::Vibration { position: 2, amplitude: 8, frequency: 30 });
        let untouched = edit_effect(vib, 0.0, 8, 1.0);
        assert_eq!(untouched, vib);
        let quiet = edit_effect(vib, 1.0, 8, 0.0);
        assert_eq!(quiet, [0u8; 11]);
    }

    #[test]
    fn gear_click_lets_go_then_clicks_then_resumes() {
        let click = GearClick { start: 1000, effect: gear_click_effect() };
        let encoded = enc(click.effect);
        assert_eq!(encoded[0], 0x25);
        assert_eq!(encoded[3] & 7, 7);
        let vibe = enc(gear_vibe_effect());
        assert_eq!(vibe[0], 0x26);
        assert!(gear_click_phase(&click, 999, false).is_none());
        assert_eq!(gear_click_phase(&click, 1000, false), Some(Trigger::Off));
        assert_eq!(gear_click_phase(&click, 1069, false), Some(Trigger::Off));
        assert_eq!(gear_click_phase(&click, 1070, false), Some(click.effect));
        assert_eq!(gear_click_phase(&click, 1114, false), Some(click.effect));
        assert_eq!(gear_click_phase(&click, 1115, false), Some(gear_vibe_effect()));
        assert_eq!(gear_click_phase(&click, 1179, false), Some(gear_vibe_effect()));
        assert!(gear_click_phase(&click, 1180, false).is_none());
        assert!(gear_click_phase(&click, 999, true).is_none());
        assert_eq!(gear_click_phase(&click, 1000, true), Some(gear_press_effect()));
        assert_eq!(gear_click_phase(&click, 1024, true), Some(gear_press_effect()));
        assert_eq!(gear_click_phase(&click, 1025, true), Some(Trigger::Off));
        assert_eq!(gear_click_phase(&click, 1094, true), Some(Trigger::Off));
        assert_eq!(gear_click_phase(&click, 1095, true), Some(gear_vibe_effect()));
        assert_eq!(gear_click_phase(&click, 1159, true), Some(gear_vibe_effect()));
        assert!(gear_click_phase(&click, 1160, true).is_none());
        let press = enc(gear_press_effect());
        assert_eq!(press[0], 0x21);
        assert_eq!(u16::from_le_bytes([press[1], press[2]]), 0x03ff);
    }
}
