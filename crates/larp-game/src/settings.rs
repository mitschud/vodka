//! The title's graphics settings the layer offers the player (the
//! settings file and the menu over the game, `larp_hle::settings`):
//! where each lies in the title's settings block, its type, the values
//! offered, and when a change reaches the picture.
//!
//! The block (0x6F8 bytes) is the one `frame_settings_mgr_apply` takes
//! and makes current: a profile part at +0x10 and the system part at
//! +0x450, whose graphics part is at +0x460, its advanced graphics part
//! at +0x4E0 and its video part at +0x628. Offsets here are of the
//! block, as read in the title's code.

/// The size of a settings block.
pub const BLOCK_SIZE: usize = 0x6F8;

/// How a field is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool,
    U32,
    I32,
    F32,
}

/// What an option sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A field of the title's settings block, at this offset.
    Field { at: usize, kind: Kind },
    /// The render size while an upscaler of ours answers the title's, as
    /// a part of the output size (`apps/larp` `fsr_render_size`).
    UpscalerScale,
    /// The driver's low latency mode (`larp_gpu::reflex`): 0 off, 1 on,
    /// 2 on with boost.
    Reflex,
    /// Experimental NVIDIA Reflex 2 Frame Warp: 0 off (default), 1 on.
    FrameWarp,
    /// The most Frame Warp turns a frame, in degrees
    /// (`larp_gpu::framewarp::set_reach`).
    FrameWarpReach,
    /// What answers the title's upscaler (`larp_gpu::dlss`): 0 the
    /// title's own, 1 DLSS, 2 FSR.
    Upscaler,
    /// The upscaled picture's sharpening (`larp_gpu::sharpen`): 0 off
    /// to 1.
    Sharpening,
    /// Which sharpening filter runs on DLSS output (`larp_gpu::sharpen`):
    /// 0 AMD RCAS (default), 1 AMD CAS.
    Sharpener,
    /// DLSS Ray Reconstruction: 0 off, 1 on.
    RayReconstruction,
    /// DLSS 5 neural rendering on the finished picture
    /// (`larp_gpu::dlss::nr`, experimental): 0 off, 1 on.
    NeuralRendering,
    /// The size its model works at, each side as a part of the picture's
    /// (`larp_gpu::dlss::nr::ask_scale`): 1, 0.75, 0.5 or 0.25.
    NeuralRenderingScale,
    /// The pictures frame generation makes to each of the title's frames
    /// (`larp_gpu::dlssfg`): 0 none, 1 to 3.
    FrameGeneration,
    /// What generates them (`larp_gpu::dlssfg`): 1 DLSS, 2 FSR.
    FrameGenerator,
    /// The levels below the title's choice every streamed texture is asked
    /// for (`larp_gpu::cardmem` `ask_texture_drop`): 0 to 2.
    TextureDetail,
    /// The title's first-person camera: 0 off, 1 on.
    FirstPerson,
    /// Horizontal field of view in whole degrees at 16:9. Default leaves the camera alone.
    FirstPersonFov,
    /// One of the title's screen effects ([`ScreenEffect`]): 0 left out, 1 kept (the
    /// title's own look).
    ScreenEffect(ScreenEffect),
    /// A size, two u32 fields of the title's settings block: the width at
    /// `width_at`, the height at `height_at`. Its choices' values are
    /// [`size`]'s.
    OutputSize { width_at: usize, height_at: usize },
    /// How the presentation window is shown (`larp_gpu::ask_display_mode`):
    /// 0 windowed, 1 borderless fullscreen (default; Alt+Enter toggles).
    DisplayMode,
    /// HDR10 output (`larp_gpu::hdr::ask_hdr`): 0 off (SDR), 1 on (HDR10).
    Hdr,
    /// Nits the title's interface planes and the layer's overlays are
    /// shown at on an HDR10 output (`larp_gpu::hdr::ask_paper_white`).
    HdrPaperWhite,
    /// Composite draw distance scale (`lod_scale`, `grass_lod`, and inverse
    /// `small_cull_threshold` for `< 100%`) applied dynamically to un-overridden fields.
    DrawScale,
    /// Live ambient & scenario pedestrian crowd density multiplier (`larp_hle::population`).
    CrowdDensity,
    /// Live road & parked vehicle traffic density multiplier (`larp_hle::population`).
    TrafficDensity,
    /// F9 performance overlay size relative to the monitor's text scale.
    PanelScale,
    /// Live override of the launcher rain fix. Default follows LARP_RAIN_FIX.
    RainFix,
    /// When the performance advisor shows alerts or its limiter bar
    /// (`larp_gpu::overlay::advisor::Mode`): 0 off, 1 auto (problems only,
    /// default), 2 always.
    PerfAlerts,
    /// How strong one of the pad's sticks is (`larp_hle` `gameinput::sticks`).
    StickSensitivity(Stick),
    /// How one of the pad's sticks answers small moves: 0 linear, 1 quadratic.
    StickCurve(Stick),
    /// One of the extra DualSense effect options (`DualSense` F10 page);
    /// `env` is its configuration variable, `default` its label at default.
    DualSense { env: &'static str, default: &'static str },
}

/// One of the pad's sticks ([`Target::StickSensitivity`], [`Target::StickCurve`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stick {
    Left,
    Right,
}

impl Target {
    /// The text of what the layer does with one of its own options left
    /// at default. Title fields and profile-dependent options have no
    /// single fixed value.
    pub const fn layer_default(self) -> Option<&'static str> {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } => None,
            Target::Upscaler => Some("DLSS where the card has it, else FSR"),
            Target::UpscalerScale => None,
            Target::Sharpening => Some("0.2"),
            Target::RayReconstruction => Some("off"),
            Target::NeuralRendering => Some("off"),
            Target::NeuralRenderingScale => Some("100%"),
            Target::Sharpener => Some("rcas"),
            Target::Reflex => Some("on"),
            Target::FrameWarp => Some("off"),
            Target::FrameWarpReach => Some("1.9"),
            Target::FrameGeneration => Some("off"),
            Target::FrameGenerator => Some("DLSS where the card has it, else FSR"),
            Target::TextureDetail => Some("full"),
            Target::FirstPerson => Some("off"),
            Target::FirstPersonFov => Some("game"),
            Target::ScreenEffect(_) => Some("on"),
            Target::DisplayMode => Some("borderless"),
            Target::Hdr => Some("off"),
            Target::HdrPaperWhite => Some("150"),
            Target::RainFix => Some("launcher"),
            Target::PerfAlerts => Some("auto"),
            Target::StickCurve(_) => Some("linear"),
            Target::DualSense { default, .. } => Some(default),
            Target::DrawScale
            | Target::CrowdDensity
            | Target::TrafficDensity
            | Target::PanelScale
            | Target::StickSensitivity(_) => Some("100%"),
        }
    }

    /// Whether it sets fields of the title's settings block (else it is one
    /// of the layer's own options).
    pub const fn in_block(self) -> bool {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } | Target::DrawScale => true,
            Target::UpscalerScale
            | Target::Reflex
            | Target::FrameWarp
            | Target::FrameWarpReach
            | Target::Upscaler
            | Target::Sharpening
            | Target::Sharpener
            | Target::RayReconstruction
            | Target::NeuralRendering
            | Target::NeuralRenderingScale
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::FirstPerson
            | Target::FirstPersonFov
            | Target::ScreenEffect(_)
            | Target::DisplayMode
            | Target::Hdr
            | Target::HdrPaperWhite
            | Target::CrowdDensity
            | Target::TrafficDensity
            | Target::PanelScale
            | Target::RainFix
            | Target::PerfAlerts
            | Target::StickSensitivity(_)
            | Target::StickCurve(_)
            | Target::DualSense { .. } => false,
        }
    }
}

/// One of the title's screen effects the layer can leave out ([`Target::ScreenEffect`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenEffect {
    /// Depth of field: the circle of confusion made 0 (`larp_gpu::shader_cache`).
    DepthOfField,
    /// The vignette of the final composite (`larp_gpu::shader_cache`).
    Vignette,
    /// The darker vignette when aiming or moving fast (`apps/larp` `hooks::aim_vignette`).
    AimVignette,
    /// The screen gradient behind the dark screen edges, in the composite and the
    /// local-exposure grid (`larp_gpu::shader_cache`).
    DarkEdges,
    /// Heat-haze shimmer distortion in `PS_EarlyComposite_HeatHaze_*` and
    /// `CS_*ApplyDiffusionInScattering_HeatHaze` (`larp_gpu::shader_cache`).
    HeatHaze,
}

/// A size as one number, a [`Choice`]'s value for [`Target::OutputSize`]:
/// width x 65536 + height. Both sides are below 65536, so the number is
/// below 2^32 and an f64 holds it exactly; [`size_of`] gives the two back.
pub const fn size(width: u32, height: u32) -> f64 {
    (width as u64 * 65536 + height as u64) as f64
}

/// The width and the height of a number made by [`size`].
pub fn size_of(v: f64) -> (u32, u32) {
    let n = v as u64;
    ((n >> 16) as u32, (n & 0xFFFF) as u32)
}

/// The output sizes in the title's own fixed mode list (all 16:9). Any
/// other size of the Resolution option needs `larp-ultrawide`'s
/// any-resolution patches to be shown at that size.
pub const TITLE_SIZES: [(u32, u32); 5] = [
    (3840, 2160),
    (2560, 1440),
    (1920, 1080),
    (1664, 936),
    (1280, 720),
];

/// Whether the title lists `(width, height)` itself ([`TITLE_SIZES`]).
pub fn title_lists(width: u32, height: u32) -> bool {
    TITLE_SIZES.contains(&(width, height))
}

/// The largest the title's UI plane (its second set of back buffers) gets
/// for a `width` x `height` output, for the back-buffer budget: 3840x2160
/// for the sizes it lists; for any other, the size `larp-ultrawide` lays
/// the UI out at with default HUD scale, including the pause map adjustment
/// at native scale. On Series S the patches set the plane's target to this
/// size while `larp_hle` keeps `uiResolution` at 3840x2160.
pub fn ui_plane(width: u32, height: u32) -> (u32, u32) {
    if width == 0 || height == 0 || title_lists(width, height) {
        return (3840, 2160);
    }
    let (w, h) = (f64::from(width), f64::from(height));
    let mut k = (2160.0 / h)
        .max(3840.0 / w)
        .max(1.0)
        .min(16384.0 / w.max(h));
    if (k - 1.0).abs() <= 1e-3 {
        if u64::from(width) * 9 == u64::from(height) * 16 {
            return (width, height);
        }
        k = 1.01;
    }
    ((w * k).round() as u32, (h * k).round() as u32)
}

/// The size a `LARP_RESOLUTION`-style text names, if it is one of the
/// Resolution option's choices (case ignored, e.g. `2560x1600`).
pub fn output_choice(text: &str) -> Option<(u32, u32)> {
    let def = SETTINGS
        .iter()
        .find(|s| matches!(s.target, Target::OutputSize { .. }))?;
    def.choices
        .iter()
        .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
        .map(|c| size_of(c.value))
}

/// When a changed value reaches the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// While it runs: the title does not list the field among those
    /// whose change needs a restart (`frame_settings_needs_restart_cmp`),
    /// and the change goes the way the title's own changes go (its
    /// settings manager's set, then its commit at the manager's update).
    Now,
    /// While it runs, by the title's frame reset: the title lists the
    /// field among those whose change it keeps apart
    /// (`frame_settings_needs_restart_cmp`). Its settings manager's set
    /// puts such a change into its restart-pending block and asks for a
    /// frame reset; at the next frame boundary the render thread commits
    /// the block, gives the alias pool back, runs the 48 callbacks that
    /// make the targets, pools and passes again from the current
    /// settings, and builds the pool anew (the frame reset).
    /// The change goes to the same set as one that takes
    /// effect at once.
    Reset,
    /// At the next start, for the reason given. Only [`Setting::at_launch`]
    /// options are excluded from the file and menu.
    Start(&'static str),
}

/// The page of the menu and the section of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Fields whose effect was read in the title's code or measured, and
    /// the layer's own options.
    Picture,
    /// Fields the title reads whose effect on this host is not known.
    Untested,
    /// Extra DualSense effects (F10 -> DualSense).
    Dualsense,
}

/// One value offered: its text in the file and the menu, and the number
/// stored (as the field's kind; for one of the layer's own options, as its
/// [`Target`] says).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub text: &'static str,
    pub value: f64,
}

/// One option: of the file and the menu, or given at the launch alone
/// ([`Setting::at_launch`]).
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// The file's key (ours, not the title's); the option's name in the log.
    pub key: &'static str,
    pub page: Page,
    pub label: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    pub target: Target,
    pub choices: &'static [Choice],
    pub when: When,
    /// An environment variable that sets the same thing and wins over
    /// the file.
    pub env: Option<&'static str>,
}

impl Setting {
    /// The launcher calls the profile-dependent upscaler default Auto.
    pub fn is_default_value(&self, value: &str) -> bool {
        value.eq_ignore_ascii_case("default")
            || (self.target == Target::UpscalerScale && value.eq_ignore_ascii_case("auto"))
    }

    /// Omitted from F10 and its generated settings.ini template. The launcher can opt in.
    /// None is now: Reflex 2 Frame Warp is listed in F10 with its reach.
    pub const fn ini_only(&self) -> bool {
        false
    }


    /// Whether the option is given at the launch alone, by its environment
    /// variable: the output size, which the launcher passes through
    /// `LARP_RESOLUTION` instead of writing into `settings.ini`.
    pub const fn at_launch(&self) -> bool {
        matches!(self.target, Target::OutputSize { .. })
    }
}

/// An option given at the launch alone has a variable to be given by.
const _: () = {
    let mut i = 0;
    while i < SETTINGS.len() {
        assert!(!SETTINGS[i].at_launch() || SETTINGS[i].env.is_some());
        i += 1;
    }
};

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

// Keep the INI text and the slider's numeric steps identical.
macro_rules! numbers {
    ($($angle:literal),+ $(,)?) => {
        &[$(c(stringify!($angle), $angle as f64)),+]
    };
}

const SWITCH: &[Choice] = &[c("off", 0.0), c("on", 1.0)];
/// The title's quality levels (its enum table 0x146D70D18 also has
/// Custom 4 and Special 5, which are not offered).
const QUALITY: &[Choice] = &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0)];
/// Quality levels plus the title's Custom (4) level, for fields whose Series S
/// defaults use it (volumetrics, water).
const QUALITY_CUSTOM: &[Choice] = &[
    c("low", 0.0),
    c("medium", 1.0),
    c("high", 2.0),
    c("ultra", 3.0),
    c("custom", 4.0),
];
const DRAW_SCALE: &[Choice] = &[
    c("20%", 0.20),
    c("30%", 0.30),
    c("40%", 0.40),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
const PANEL_SCALES: &[Choice] = &[
    c("75%", 0.75),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
    c("200%", 2.0),
];

/// `perf_alerts`, in the order the launcher and F10 offer them.
const PERF_ALERTS: &[Choice] = &[c("auto", 1.0), c("always", 2.0), c("off", 0.0)];

const STICK_SCALES: &[Choice] = &[
    c("25%", 0.25),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("110%", 1.10),
    c("120%", 1.20),
    c("130%", 1.30),
    c("140%", 1.40),
    c("150%", 1.50),
    c("175%", 1.75),
    c("200%", 2.0),
];
const STICK_CURVES: &[Choice] = &[c("linear", 0.0), c("quadratic", 1.0)];

const DENSITY_SCALE: &[Choice] = &[
    c("0%", 0.0),
    c("10%", 0.10),
    c("25%", 0.25),
    c("40%", 0.40),
    c("50%", 0.50),
    c("65%", 0.65),
    c("75%", 0.75),
    c("85%", 0.85),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
/// Nits for the title's HDR peak brightness.
const HDR_PEAKS: &[Choice] = numbers![
    400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000,
    2500, 3000, 4000,
];
/// The title's 0 to 100 HDR sliders, in steps of 5.
const HDR_LEVELS: &[Choice] = numbers![
    0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95, 100,
];
/// Nits for the interface's white on an HDR10 output (BT.2408 puts it at 203).
const HDR_PAPER_WHITES: &[Choice] = numbers![80, 100, 120, 150, 180, 203, 250, 300, 400, 500];

const fn field(at: usize, kind: Kind) -> Target {
    Target::Field { at, kind }
}

const fn untested(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting { key, page: Page::Untested, label, about, target: field(at, kind), choices, when, env: None }
}

/// Every option: those of the file and the menu in their order there, and
/// the one given at the launch alone. Left out of the
/// title's graphics, advanced graphics and video parts: what the layer's
/// presentation decides on this host (adapter and output, the other
/// resolutions, refresh rate, the window, triple buffering) and, of the
/// HDR fields, whether HDR is on (the layer's `hdr` decides), the defaults
/// the title's own menu starts from, and the filmic switch (no effect on
/// the picture was measured).
pub const SETTINGS: &[Setting] = &[
    Setting {
        key: "resolution",
        page: Page::Picture,
        label: "Resolution",
        about: "Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it).",
        // video.resolutionFullscreen: frame_settings_fill_device_cfg copies
        // it into the device config and takes the mode of that size from
        // the title's own fixed list ([`TITLE_SIZES`]; one not in it
        // becomes a listed one there, while the frame resets take the
        // setting as it is). rdev_init makes the window and the back
        // buffers at the config's size, once; nothing makes the back
        // buffers again for a changed size. For unlisted sizes (16:10
        // and 3440x1440), `apps/larp` starts `larp-ultrawide`'s any-resolution
        // patches for them, which put the size in the list and give the
        // camera, the UI and the render pools its aspect.
        target: Target::OutputSize { width_at: 0x654, height_at: 0x658 },
        choices: &[
            c("3840x2400", size(3840, 2400)),
            c("3840x2160", size(3840, 2160)),
            c("3440x1440", size(3440, 1440)),
            c("2560x1600", size(2560, 1600)),
            c("2560x1440", size(2560, 1440)),
            c("1920x1200", size(1920, 1200)),
            c("1920x1080", size(1920, 1080)),
            c("1680x1050", size(1680, 1050)),
            c("1664x936", size(1664, 936)),
            c("1280x800", size(1280, 800)),
            c("1280x720", size(1280, 720)),
        ],
        when: When::Start("the title makes its window and back buffers at this size once, at start"),
        env: Some("LARP_RESOLUTION"),
    },
    Setting {
        key: "display_mode",
        page: Page::Picture,
        label: "Window mode",
        about: "Borderless: fills the whole monitor with Direct Flip and instant Alt+Tab (default). Windowed: standard movable window with a frame. Alt+Enter toggles while playing.",
        target: Target::DisplayMode,
        choices: &[c("borderless", 1.0), c("windowed", 0.0)],
        when: When::Now,
        env: Some("LARP_DISPLAY_MODE"),
    },
    Setting {
        key: "hdr",
        page: Page::Picture,
        label: "HDR10",
        about: "HDR10 output (BT.2020 PQ). Requires Windows HDR turned on for your display; falls back cleanly to SDR otherwise.",
        target: Target::Hdr,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("the title queries HDR capability once at startup"),
        env: Some("LARP_HDR"),
    },
    // The title's HDR fields, in its graphics part beside gamma: the
    // hdrPeakBrightness, hdrBlackLevels and hdrIntensity of its
    // settings.xml. Written into a live block they change nothing; the
    // title takes them at its settings manager's apply. Their effect was
    // measured on HDR10 captures (Game Bar, scRGB in nits) of one scene,
    // switching through F10 a few seconds apart, as below.
    Setting {
        key: "hdr_peak_brightness",
        page: Page::Picture,
        label: "HDR peak brightness",
        about: "Brightest highlights in HDR, in nits. Set it to your display's peak brightness. The game's default is 1000.",
        // graphics.hdrPeakBrightness (the title's default,
        // hdrPeakBrightnessGameDefaultNits, is 1000): the brightest pixel
        // went to about 450, 1050 and 1950 nits at 400, 1000 and 2000,
        // the 99th percentile to 240, 370 and 480, while the median
        // stayed near 50.
        target: field(0x484, Kind::U32),
        choices: HDR_PEAKS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_black_level",
        page: Page::Picture,
        label: "HDR black level",
        about: "How dark the shadows get in HDR. Lower gives deeper blacks. The game's default is 50.",
        // graphics.hdrBlackLevels: the darkest pixel went to about 0.21,
        // 0.34 and 1.1 nits at 0, 50 and 100, the 0.1th percentile to
        // 0.59, 0.75 and 1.37; the brighter pixels stayed.
        target: field(0x488, Kind::U32),
        choices: HDR_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_brightness",
        page: Page::Picture,
        label: "HDR brightness",
        about: "Overall brightness of the picture in HDR. Highlights stay under the peak brightness. The game's default is 50.",
        // graphics.hdrIntensity: the median went to about 9, 55 and 91
        // nits at 0, 50 and 100; the brightest pixel stayed under the
        // peak brightness (about 1020 nits at 100 with a 1000 peak).
        target: field(0x474, Kind::U32),
        choices: HDR_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_paper_white",
        page: Page::Picture,
        label: "HDR HUD brightness",
        about: "Brightness of the HUD, the game's menus and the F9 and F10 overlays in HDR, in nits. The default is 150.",
        target: Target::HdrPaperWhite,
        choices: HDR_PAPER_WHITES,
        when: When::Now,
        env: Some("LARP_HDR_PAPER_WHITE"),
    },
    Setting {
        key: "frame_rate",
        page: Page::Picture,
        label: "Frame-rate cap",
        about: "Frames a second the title aims for: the frame interval it asks for and the least step of its game clock.",
        // video.frameRateLimit: frame_settings_apply_display_q makes the
        // target interval and the game timer's least step from it at
        // every apply.
        target: field(0x660, Kind::U32),
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("60", 60.0)],
        when: When::Now,
        env: Some("LARP_FRAME_RATE"),
    },
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "Upscaler",
        about: "Game Default (TAAU) uses the game's upscaler. At 1920x1080 it renders at 1280x720. Select DLSS, FSR or XeSS to change the render scale.",
        target: Target::Upscaler,
        choices: &[c("off", 0.0), c("dlss", 1.0), c("fsr", 2.0), c("xess", 3.0)],
        when: When::Reset,
        env: Some("LARP_UPSCALER"),
    },
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "Upscaler mode",
        about: "Series S defaults to Quality (1280x720 at 1920x1080), Series X to Performance. Native DLAA on Series S is experimental up to 2560x1440.",
        target: Target::UpscalerScale,
        choices: &[
            c("native", 1.0),
            c("ultra quality", 0.77),
            c("quality", 2.0 / 3.0),
            c("balanced", 0.58),
            c("performance", 0.5),
            c("ultra performance", 1.0 / 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER_SCALE"),
    },
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "Upscaler sharpening",
        about: "Sharpening strength for the upscaled picture (off to 1.0): runs AMD RCAS or CAS under DLSS, FSR's own RCAS under FSR, none with the title's own upscaler.",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "upscaler_sharpener",
        page: Page::Picture,
        label: "DLSS sharpener",
        about: "Sharpening filter used with DLSS: AMD RCAS (anti-ringing + denoise, default) or AMD CAS (contrast-adaptive micro-contrast). Switches live.",
        target: Target::Sharpener,
        choices: &[c("rcas", 0.0), c("cas", 1.0)],
        when: When::Now,
        env: Some("LARP_SHARPENER"),
    },
    Setting {
        key: "ray_reconstruction",
        page: Page::Picture,
        label: "Ray Reconstruction",
        about: "Use DLSS to denoise ray-traced reflections and shadows. Requires nvngx_dlssd.dll. The title's spatial filters are configured at startup.",
        target: Target::RayReconstruction,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_RR"),
    },
    Setting {
        key: "neural_rendering",
        page: Page::Picture,
        label: "Neural Rendering (DLSS 5)",
        about: "Off by default. Native Windows + upscaler. Get Runtimes in System. RTX 50 uses NVIDIA-signed NGX. RTX 20/30/40 uses hash-pinned openNR.",
        target: Target::NeuralRendering,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_scale",
        page: Page::Picture,
        label: "Neural Rendering resolution",
        about: "Sets the model resolution. Lower settings reduce GPU work and fine detail. The display resolution stays the same.",
        target: Target::NeuralRenderingScale,
        choices: &[c("100%", 1.0), c("75%", 0.75), c("50%", 0.5), c("25%", 0.25)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "Frame generation",
        about: "Pictures generated between the title's frames: one, two or three to each (2x to 4x; FSR is 2x; XeSS is 2x on NVIDIA/AMD and up to 4x on Intel Arc). Needs DLSS, FSR or XeSS upscaling.",
        target: Target::FrameGeneration,
        choices: &[c("off", 0.0), c("2x", 1.0), c("3x", 2.0), c("4x", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "Frame generator",
        about: "What generates the pictures between the title's frames: NVIDIA DLSS frame generation (Streamline; RTX 40/50 or MFG-Unlocker), AMD FSR (2x on any card), or Intel XeSS (2x on NVIDIA/AMD, 2x-4x on Intel Arc; libxess_fg.dll + libxell.dll in xess\\ beside vodka.exe; takes effect on restart).",
        target: Target::FrameGenerator,
        choices: &[c("dlss", 1.0), c("fsr", 2.0), c("xess", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
    Setting {
        key: "reflex",
        page: Page::Picture,
        label: "NVIDIA Reflex",
        about: "The driver starts each frame's game tick as late as the card can take the frame, so what the pad does shows sooner. Boost also holds the card at its highest clock. NVIDIA cards.",
        target: Target::Reflex,
        choices: &[c("off", 0.0), c("on", 1.0), c("boost", 2.0)],
        when: When::Now,
        env: Some("LARP_REFLEX"),
    },
    Setting {
        key: "frame_warp",
        page: Page::Picture,
        label: "Reflex 2 Frame Warp",
        about: "Experimental. Warps the 3D view to your aim. RTX, nvngx_latewarp.dll and an upscaler. Alone or with DLSS FG, not FSR/XeSS FG. Off by default.",
        target: Target::FrameWarp,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_warp_reach",
        page: Page::Picture,
        label: "Frame Warp reach",
        about: "Degrees Frame Warp may turn a frame (less in 3rd person, vehicles, low FPS). Above 1.9 leaves NGX's cleanest kernel: more edge smear.",
        target: Target::FrameWarpReach,
        choices: &[c("1.0", 1.0), c("1.5", 1.5), c("1.9", 1.9), c("2.5", 2.5), c("3.0", 3.0), c("4.0", 4.0)],
        when: When::Now,
        env: Some("LARP_FRAME_WARP_MAX_DEG"),
    },
    Setting {
        key: "texture_detail",
        page: Page::Picture,
        label: "Texture detail",
        about: "Streamed textures one or two levels coarser than the title asks for, at every distance: each level down takes about three quarters off the nearest textures' memory on the card. For a card whose memory fills (the VRAM row of the panel, F9).",
        target: Target::TextureDetail,
        choices: &[c("full", 0.0), c("1 level down", 1.0), c("2 levels down", 2.0)],
        when: When::Now,
        env: Some("LARP_TEXTURE_DETAIL"),
    },
    Setting {
        key: "depth_of_field",
        page: Page::Picture,
        label: "Depth of field",
        about: "Experimental. Off: no depth-of-field blur, everything stays in focus.",
        target: Target::ScreenEffect(ScreenEffect::DepthOfField),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_DEPTH_OF_FIELD"),
    },
    Setting {
        key: "first_person",
        page: Page::Picture,
        label: "First-person view",
        about: "Switches to the character's view on foot and while driving. F7 also toggles it. Game build 1.0.2.1 only.",
        target: Target::FirstPerson,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FIRST_PERSON"),
    },
    Setting {
        key: "first_person_fov",
        page: Page::Picture,
        label: "First-person FOV",
        about: "Base horizontal field of view at 16:9. Zoom still works.",
        target: Target::FirstPersonFov,
        choices: numbers![
            70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
            80, 81, 82, 83, 84, 85, 86, 87, 88, 89,
            90, 91, 92, 93, 94, 95, 96, 97, 98, 99,
            100, 101, 102, 103, 104, 105, 106, 107, 108, 109,
            110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120,
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "vignette",
        page: Page::Picture,
        label: "Vignette",
        about: "Experimental. Off: the corners of the picture are not darkened (the final pass runs a little slower).",
        target: Target::ScreenEffect(ScreenEffect::Vignette),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_VIGNETTE"),
    },
    Setting {
        key: "aim_vignette",
        page: Page::Picture,
        label: "Aim and speed vignette",
        about: "Experimental, game build 1.0.2.1 only. Off: no dark vignette when aiming or moving fast; the exposure then stays as it is too.",
        target: Target::ScreenEffect(ScreenEffect::AimVignette),
        choices: SWITCH,
        when: When::Start("the title's code is patched for it once, before it runs"),
        env: Some("LARP_AIM_VIGNETTE"),
    },
    Setting {
        key: "dark_edges",
        page: Page::Picture,
        label: "Dark screen edges",
        about: "Experimental, partial: if square blocks show, turn it back on. Off: the top, bottom and sides are not darkened.",
        target: Target::ScreenEffect(ScreenEffect::DarkEdges),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_DARK_EDGES"),
    },
    Setting {
        key: "heat_haze",
        page: Page::Picture,
        label: "Heat haze",
        about: "Experimental. Off: skips heat shimmer distortion while keeping sky and atmosphere intact.",
        target: Target::ScreenEffect(ScreenEffect::HeatHaze),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_HEAT_HAZE"),
    },
    Setting {
        key: "draw_scale",
        page: Page::Picture,
        label: "Draw distance scale",
        about: "Scales object and grass detail distances and raises small-object culling below 100% to cut CPU draw calls live.",
        target: Target::DrawScale,
        choices: DRAW_SCALE,
        when: When::Now,
        env: Some("LARP_DRAW_SCALE"),
    },
    Setting {
        key: "crowd_density",
        page: Page::Picture,
        label: "Crowd density",
        about: "Scales ambient pedestrian and scenario spawn density live (0% to 150%) to cut CPU AI and draw load (1.0.2.1).",
        target: Target::CrowdDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_CROWD_DENSITY"),
    },
    Setting {
        key: "traffic_density",
        page: Page::Picture,
        label: "Traffic density",
        about: "Scales road and parked vehicle spawn density live (0% to 150%) to cut CPU simulation and draw load (1.0.2.1).",
        target: Target::TrafficDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_TRAFFIC_DENSITY"),
    },
    Setting {
        key: "scaling_mode",
        page: Page::Picture,
        label: "Render scale (title's)",
        about: "The title's own render size as a part of the output size; while DLSS or FSR upscales its size is used instead.",
        // advancedGraphics.scalingMode: frame_render_ratio_by_mode_q.
        target: field(0x594, Kind::I32),
        choices: &[
            c("1/1", 0.0),
            c("1/2", 1.0),
            c("2/3", 2.0),
            c("3/4", 3.0),
            c("4/5", 4.0),
            c("5/6", 5.0),
            c("7/8", 6.0),
            c("9/10", 7.0),
            c("11/12", 8.0),
            c("14/15", 9.0),
            c("29/30", 10.0),
        ],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "taa",
        page: Page::Picture,
        label: "Temporal anti-aliasing",
        about: "The title's temporal anti-aliasing: 0 turns it off, above 0 on (1 is the title's default).",
        // graphics.taa: frame_settings_apply_sharpen_taa_fsr (> 0, == 1).
        target: field(0x4CC, Kind::I32),
        choices: &[c("0", 0.0), c("1", 1.0), c("2", 2.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur",
        page: Page::Picture,
        label: "Motion blur",
        about: "The title's motion blur.",
        // advancedGraphics.motionBlur: frame_settings_apply_motion_blur.
        target: field(0x56C, Kind::Bool),
        choices: SWITCH,
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur_limit",
        page: Page::Picture,
        label: "Motion blur limit",
        about: "Longest blur, the limit of the motion blur's length (the title's default is 16).",
        // advancedGraphics.motionBlurLimit: read every frame by
        // frame_settings_apply_motion_blur.
        target: field(0x570, Kind::F32),
        choices: &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "motion_blur_scale",
        page: Page::Picture,
        label: "Motion blur scale",
        about: "Strength of the motion blur, a factor on its length (the title's default is 1).",
        target: field(0x574, Kind::F32),
        choices: &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "gamma",
        page: Page::Picture,
        label: "Gamma",
        about: "The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).",
        // graphics.gamma: frame_render_settings_init_q at the renderer's
        // start, and frame_settings_listener_gamma_q, a listener of the
        // settings manager's, at every apply that changes it.
        target: field(0x490, Kind::U32),
        choices: &[
            c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
            c("8", 8.0), c("9", 9.0), c("10", 10.0), c("11", 11.0), c("12", 12.0), c("13", 13.0), c("14", 14.0),
            c("15", 15.0), c("16", 16.0), c("17", 17.0), c("18", 18.0), c("19", 19.0), c("20", 20.0), c("21", 21.0),
            c("22", 22.0), c("23", 23.0), c("24", 24.0), c("25", 25.0), c("26", 26.0), c("27", 27.0), c("28", 28.0),
            c("29", 29.0), c("30", 30.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "sync_interval",
        page: Page::Picture,
        label: "Sync interval",
        about: "Display refreshes a frame; it sets the frame rate only while the frame-rate cap is 0.",
        // video.vSync: frame_settings_target_fps.
        target: field(0x664, Kind::U32),
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "rain_fix",
        page: Page::Picture,
        label: "Rain Fix override (F10)",
        about: "Default follows the launcher. On or Off overrides it immediately. Missions and cutscenes keep their own rain.",
        target: Target::RainFix,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "panel_scale",
        page: Page::Picture,
        label: "Performance overlay size",
        about: "Resize the F9 performance overlay and its text. Large sizes shrink to fit the screen.",
        target: Target::PanelScale,
        choices: PANEL_SCALES,
        when: When::Now,
        env: Some("LARP_PANEL_SCALE"),
    },
    Setting {
        key: "perf_alerts",
        page: Page::Picture,
        label: "Perf Alerts",
        about: "Auto warns only when VRAM, memory or shader compiling hurts FPS (F11 hides it). Always shows what limits FPS at the top. Off: none.",
        target: Target::PerfAlerts,
        choices: PERF_ALERTS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "left_stick_sensitivity",
        page: Page::Picture,
        label: "Left stick sensitivity",
        about: "Controller only. Below 100%, a full push reduces movement and steering.",
        target: Target::StickSensitivity(Stick::Left),
        choices: STICK_SCALES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "left_stick_curve",
        page: Page::Picture,
        label: "Left stick curve",
        about: "Controller only. Quadratic softens small moves and keeps the full push.",
        target: Target::StickCurve(Stick::Left),
        choices: STICK_CURVES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "right_stick_sensitivity",
        page: Page::Picture,
        label: "Right stick sensitivity",
        about: "Controller only. Below 100%, a full push turns the camera more slowly.",
        target: Target::StickSensitivity(Stick::Right),
        choices: STICK_SCALES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "right_stick_curve",
        page: Page::Picture,
        label: "Right stick curve",
        about: "Controller only. Quadratic softens small moves and keeps the full push.",
        target: Target::StickCurve(Stick::Right),
        choices: STICK_CURVES,
        when: When::Now,
        env: None,
    },
    untested("desired_fps", "Desired frame rate", "A frame rate the title keeps beside the cap; no reader of it was found.", 0x49c, Kind::U32, &[c("30", 30.0), c("40", 40.0), c("60", 60.0)], When::Now),
    untested("directional_shadow_quality", "Sun shadow quality", "Quality of the sun's shadows.", 0x4a0, Kind::I32, QUALITY, When::Reset),
    untested("global_illumination_quality", "Global illumination quality", "Quality of the global illumination.", 0x4a8, Kind::I32, QUALITY, When::Reset),
    untested("graphics_quality_preset", "Graphics quality preset", "The title's graphics preset number; no reader of it was found.", 0x4ac, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("lighting_quality", "Lighting quality", "Quality of the lighting.", 0x4b4, Kind::I32, QUALITY, When::Now),
    untested("local_shadow_quality", "Local shadow quality", "Quality of the shadows of local lights.", 0x4b8, Kind::I32, QUALITY, When::Reset),
    untested("mirror_quality", "Mirror quality", "Quality of mirror reflections.", 0x4bc, Kind::I32, QUALITY, When::Reset),
    untested("particle_quality", "Particle quality", "Quality of particles.", 0x4c0, Kind::I32, QUALITY, When::Now),
    untested("reflection_quality", "Reflection quality", "Quality of reflections.", 0x4c4, Kind::I32, QUALITY, When::Start("a crash was reported after changing reflections during play")),
    untested("subsurface_scatter_quality", "Subsurface scattering", "Quality of subsurface scattering (skin and the like).", 0x4c8, Kind::I32, QUALITY, When::Reset),
    untested("tessellation", "Tessellation", "Tessellation level.", 0x4d0, Kind::I32, QUALITY, When::Now),
    untested("texture_quality", "Texture quality", "Texture quality; no reader of it was found.", 0x4d4, Kind::I32, QUALITY, When::Now),
    untested("volumetrics_quality", "Volumetrics quality", "Quality of volumetric effects (fog, light shafts).", 0x4d8, Kind::I32, QUALITY_CUSTOM, When::Now),
    untested("water_quality", "Water quality", "Quality of water.", 0x4dc, Kind::I32, QUALITY_CUSTOM, When::Now),
    untested("async_compute_enabled", "Asynchronous compute", "Lets the title run work on its asynchronous compute queue.", 0x4f0, Kind::Bool, SWITCH, When::Now),
    untested("alpha_transmission", "Light through thin surfaces", "Quality of light through thin surfaces (leaves, cloth).", 0x4f4, Kind::I32, QUALITY, When::Now),
    untested("bvh_quality", "Ray-tracing structure quality", "Quality of the ray-tracing structures.", 0x4f8, Kind::I32, QUALITY, When::Now),
    untested("damage_models_enabled", "Damage models", "Damage models of vehicles and objects.", 0x4fc, Kind::Bool, SWITCH, When::Now),
    untested("decal_quality", "Decal quality", "Quality of decals.", 0x500, Kind::I32, QUALITY, When::Now),
    untested("decoration_resolution_shift", "Decoration texture shift", "Resolution of decoration textures, as a power-of-two shift down.", 0x504, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Reset),
    untested("deepsurface_quality", "Deep surface quality", "Quality of deep surfaces (snow, mud, sand that deforms).", 0x508, Kind::I32, QUALITY, When::Reset),
    untested("directional_screen_space_shadow_quality", "Sun screen-space shadows", "Quality of the sun's screen-space shadows.", 0x50c, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("fur_display_quality", "Fur display quality", "Quality of fur.", 0x514, Kind::I32, QUALITY, When::Now),
    untested("grass_lod", "Grass detail distance", "Distance scale of grass detail.", 0x518, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("0.8", 0.8), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("hair_gpu_memory_budget", "Hair memory budget", "Memory budget of hair on the card.", 0x51c, Kind::I32, QUALITY, When::Now),
    untested("hair_simulation_quality", "Hair simulation quality", "Quality of the hair simulation.", 0x520, Kind::I32, QUALITY, When::Now),
    untested("lod_scale", "Object detail distance", "Distance scale of object detail.", 0x524, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_global", "Texture distance, all", "Texture detail distance scale, all textures.", 0x528, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_mat_high", "Texture distance, high mat.", "Texture detail distance scale, high-detail materials.", 0x52c, Kind::F32, &[c("0.0625", 0.0625), c("0.125", 0.125), c("0.1875", 0.1875), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("tex_lod_scale_mat_med", "Texture distance, medium mat.", "Texture detail distance scale, medium-detail materials.", 0x530, Kind::F32, &[c("0.125", 0.125), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("2", 2.0)], When::Now),
    untested("tex_lod_scale_mat_low", "Texture distance, low mat.", "Texture detail distance scale, low-detail materials.", 0x534, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_buildings", "Texture distance, buildings", "Texture detail distance scale, buildings.", 0x538, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_objects", "Texture distance, objects", "Texture detail distance scale, objects.", 0x53c, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_hd", "Texture distance, HD models", "Texture detail distance scale, high-detail models.", 0x540, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_orphan_hd", "Texture distance, lone HD", "Texture detail distance scale, high-detail models without a parent.", 0x544, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_lod", "Texture distance, distant", "Texture detail distance scale, distant models.", 0x548, Kind::F32, &[c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("tex_lod_scale_slod1", "Texture distance, far 1", "Texture detail distance scale, far models, level 1.", 0x54c, Kind::F32, &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("16", 16.0)], When::Now),
    untested("tex_lod_scale_slod2", "Texture distance, far 2", "Texture detail distance scale, far models, level 2.", 0x550, Kind::F32, &[c("2", 2.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("32", 32.0)], When::Now),
    untested("tex_lod_scale_slod3", "Texture distance, far 3", "Texture detail distance scale, far models, level 3.", 0x554, Kind::F32, &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("64", 64.0)], When::Now),
    untested("tex_lod_scale_slod4", "Texture distance, far 4", "Texture detail distance scale, far models, level 4.", 0x558, Kind::F32, &[c("8", 8.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("48", 48.0), c("64", 64.0), c("128", 128.0)], When::Now),
    untested("small_cull_threshold", "Small object cull size", "Size under which small objects are not drawn.", 0x55c, Kind::F32, &[c("0", 0.0), c("0.5", 0.5), c("1", 1.0), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("max_tex_upgrades_per_frame", "Texture upgrades a frame", "Texture detail upgrades the streamer makes a frame at most.", 0x560, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("5", 5.0), c("10", 10.0), c("20", 20.0), c("40", 40.0)], When::Now),
    untested("texture_streaming_quality", "Texture streaming quality", "Quality of texture streaming.", 0x564, Kind::I32, QUALITY, When::Now),
    untested("lens_flares_screen_res_div_exponent", "Lens flare resolution shift", "Resolution of lens flares, as a power-of-two division of the screen.", 0x568, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)], When::Now),
    untested("ped_max_texture_quality", "People texture limit", "Highest texture quality of people.", 0x57c, Kind::I32, QUALITY, When::Now),
    untested("ped_prop_max_texture_quality", "People props texture limit", "Highest texture quality of people's props.", 0x580, Kind::I32, QUALITY, When::Now),
    untested("pom_quality", "Parallax occlusion quality", "Quality of parallax occlusion mapping.", 0x584, Kind::I32, QUALITY, When::Now),
    untested("rt_directional_shadows", "Ray-traced sun shadows", "Ray-traced shadows of the sun.", 0x588, Kind::I32, QUALITY, When::Now),
    untested("rt_local_shadows", "Ray-traced local shadows", "Ray-traced shadows of local lights.", 0x58c, Kind::I32, QUALITY, When::Now),
    untested("rt_lod_light_shadows", "Ray-traced distant lights", "Ray-traced shadows of distant lights.", 0x590, Kind::Bool, SWITCH, When::Now),
    untested("rt_dynamic_shadows", "Ray-traced moving shadows", "Ray-traced shadows of moving objects.", 0x591, Kind::Bool, SWITCH, When::Now),
    untested("shadow_alpha_shadow_quality", "See-through shadow quality", "Quality of shadows of see-through surfaces.", 0x59c, Kind::I32, QUALITY, When::Now),
    untested("shadow_alpha_tinted_shadows", "Tinted see-through shadows", "Tinted shadows of see-through surfaces.", 0x5a0, Kind::Bool, SWITCH, When::Now),
    untested("shadow_grass_shadows", "Grass shadows", "Quality of grass shadows.", 0x5a4, Kind::I32, QUALITY, When::Now),
    untested("shadow_long_shadows", "Long shadows", "Long shadows.", 0x5a8, Kind::Bool, SWITCH, When::Now),
    untested("shadow_particle_shadows", "Particle shadows", "Shadows of particles.", 0x5a9, Kind::Bool, SWITCH, When::Now),
    untested("shadow_soft_shadows", "Soft shadows", "Soft shadows.", 0x5ac, Kind::I32, QUALITY, When::Reset),
    untested("sharpen_intensity", "Sharpening strength (adv.)", "A second sharpening strength, of the advanced part; no reader of it was found.", 0x5b4, Kind::F32, &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("2", 2.0)], When::Now),
    untested("ssro_sample_count", "Screen-space samples", "Samples of the screen-space reflection and occlusion.", 0x5b8, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("transfer_queues_enabled", "Transfer queues", "Lets the title use its transfer queues.", 0x5c4, Kind::Bool, SWITCH, When::Now),
    untested("tree_quality", "Tree quality", "Quality of trees.", 0x5c8, Kind::I32, QUALITY, When::Now),
    untested("tree_tessellation_enabled", "Tree tessellation", "Tessellation of trees.", 0x5cc, Kind::Bool, SWITCH, When::Now),
    untested("imposter_quality", "Imposter quality", "Quality of imposters (flat stand-ins for distant objects).", 0x5d0, Kind::I32, QUALITY, When::Now),
    untested("vehicle_lod_bias", "Vehicle detail bias", "Detail bias of vehicles.", 0x5d4, Kind::F32, &[c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("vehicle_max_texture_quality", "Vehicle texture limit", "Highest texture quality of vehicles.", 0x5d8, Kind::I32, QUALITY, When::Now),
    untested("vehicle_hd_count", "High-detail vehicles", "Vehicles in high detail at once.", 0x5dc, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)], When::Now),
    untested("volumetrics_lighting_quality", "Volumetric lighting quality", "Quality of the lighting of volumetric effects.", 0x5e0, Kind::I32, QUALITY, When::Reset),
    untested("volumetrics_raymarch_resolution_unclamped", "Volumetric full resolution", "Ray marching of volumetric effects at an unclamped resolution.", 0x5e8, Kind::Bool, SWITCH, When::Reset),
    untested("water_lighting_quality", "Water lighting quality", "Quality of the lighting of water.", 0x5ec, Kind::I32, QUALITY, When::Reset),
    untested("water_reflection_res_x", "Water reflection width", "Width of the water reflection.", 0x5f0, Kind::I32, &[c("256", 256.0), c("512", 512.0), c("1024", 1024.0), c("2048", 2048.0)], When::Now),
    untested("water_reflection_res_y", "Water reflection height", "Height of the water reflection.", 0x5f4, Kind::I32, &[c("128", 128.0), c("256", 256.0), c("512", 512.0), c("1024", 1024.0)], When::Now),
    untested("water_reflection_ssr", "Water screen-space reflection", "Screen-space reflections on water.", 0x5f8, Kind::Bool, SWITCH, When::Now),
    untested("water_simulation_quality", "Water simulation quality", "Quality of the water simulation.", 0x604, Kind::I32, QUALITY, When::Reset),
    untested("water_surface_wave_sim_quality", "Water wave simulation", "Quality of the water surface wave simulation.", 0x608, Kind::I32, QUALITY, When::Now),
    untested("water_tessellation_quality", "Water tessellation", "Tessellation of water.", 0x60c, Kind::I32, QUALITY, When::Now),
    untested("weapon_max_texture_quality", "Weapon texture limit", "Highest texture quality of weapons.", 0x610, Kind::I32, QUALITY, When::Now),
    untested("world_height_shadow_quality", "Height-map shadow quality", "Quality of the world height-map shadows.", 0x614, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("map_msaa", "Map multisampling", "Multisampling of the map.", 0x618, Kind::Bool, SWITCH, When::Now),
    untested("vrs_enabled", "Variable-rate shading", "Variable-rate shading.", 0x619, Kind::Bool, SWITCH, When::Now),
    untested("timecycle_quality", "Time-of-day quality", "Quality of the time-of-day effects.", 0x61c, Kind::I32, QUALITY, When::Now),
    untested("manual_mip_bias", "Texture level bias", "Texture level bias added by hand (below 0 sharper, above 0 blurrier).", 0x620, Kind::F32, &[c("-2", -2.0), c("-1.5", -1.5), c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),

    // Extra DualSense effects (F10 -> DualSense). All layer options, live.
    Setting {
        key: "ds_gear_click",
        page: Page::Dualsense,
        label: "Gear trigger click",
        about: "Click the triggers on real gear changes: release, heavy snap or vibration, then the title's effect returns.",
        target: Target::DualSense { env: "LARP_DS_GEAR_CLICK", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_GEAR_CLICK"),
    },
    Setting {
        key: "ds_gear_strength",
        page: Page::Dualsense,
        label: "Gear click strength",
        about: "Strength of the gear click and its trigger vibration, 1-8.",
        target: Target::DualSense { env: "LARP_DS_GEAR_CLICK_STRENGTH", default: "8" },
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0), c("8", 8.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_CLICK_STRENGTH"),
    },
    Setting {
        key: "ds_gear_press_ms",
        page: Page::Dualsense,
        label: "Gear preload ms",
        about: "Feedback preload before the release when the trigger already has a title effect, in ms.",
        target: Target::DualSense { env: "LARP_DS_GEAR_PRESS_MS", default: "25" },
        choices: &[c("0", 0.0), c("10", 10.0), c("25", 25.0), c("50", 50.0), c("75", 75.0), c("100", 100.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_PRESS_MS"),
    },
    Setting {
        key: "ds_gear_release_ms",
        page: Page::Dualsense,
        label: "Gear release ms",
        about: "Off hold before the click or vibration, in ms.",
        target: Target::DualSense { env: "LARP_DS_GEAR_RELEASE_MS", default: "70" },
        choices: &[c("0", 0.0), c("35", 35.0), c("50", 50.0), c("70", 70.0), c("100", 100.0), c("150", 150.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_RELEASE_MS"),
    },
    Setting {
        key: "ds_gear_snap_ms",
        page: Page::Dualsense,
        label: "Gear snap ms",
        about: "Heavy Weapon snap duration on triggers without a title effect, in ms.",
        target: Target::DualSense { env: "LARP_DS_GEAR_SNAP_MS", default: "45" },
        choices: &[c("0", 0.0), c("20", 20.0), c("45", 45.0), c("60", 60.0), c("80", 80.0), c("100", 100.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_SNAP_MS"),
    },
    Setting {
        key: "ds_gear_vib_ms",
        page: Page::Dualsense,
        label: "Gear vibration ms",
        about: "Trigger vibration pulse duration after a gear click, in ms.",
        target: Target::DualSense { env: "LARP_DS_GEAR_VIB_MS", default: "65" },
        choices: &[c("0", 0.0), c("35", 35.0), c("50", 50.0), c("65", 65.0), c("80", 80.0), c("100", 100.0), c("130", 130.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_VIB_MS"),
    },
    Setting {
        key: "ds_gear_freq",
        page: Page::Dualsense,
        label: "Gear vibration Hz",
        about: "Frequency of the gear-click trigger vibration pulse, in Hz.",
        target: Target::DualSense { env: "LARP_DS_GEAR_CLICK_FREQ", default: "60" },
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("50", 50.0), c("60", 60.0), c("80", 80.0), c("100", 100.0), c("120", 120.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_CLICK_FREQ"),
    },
    Setting {
        key: "ds_gear_suspend_ms",
        page: Page::Dualsense,
        label: "Gear suspend ms",
        about: "Extra Off hold after the vibration before the title effect resumes, in ms.",
        target: Target::DualSense { env: "LARP_DS_GEAR_SUSPEND_MS", default: "0" },
        choices: &[c("0", 0.0), c("25", 25.0), c("50", 50.0), c("80", 80.0), c("100", 100.0), c("150", 150.0)],
        when: When::Now,
        env: Some("LARP_DS_GEAR_SUSPEND_MS"),
    },
    Setting {
        key: "ds_trigger_resistance",
        page: Page::Dualsense,
        label: "Trigger resistance",
        about: "Scales the title's trigger resistance (0x21/0x25): 0.5 softens, 1 keeps, off removes.",
        target: Target::DualSense { env: "LARP_DS_TRIGGER_RESISTANCE", default: "1" },
        choices: &[c("off", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_RESISTANCE"),
    },
    Setting {
        key: "ds_trigger_max",
        page: Page::Dualsense,
        label: "Trigger max force",
        about: "Hard ceiling 1-8 for scaled trigger resistance strengths.",
        target: Target::DualSense { env: "LARP_DS_TRIGGER_MAX", default: "8" },
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0), c("8", 8.0)],
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_MAX"),
    },
    Setting {
        key: "ds_trigger_vibration",
        page: Page::Dualsense,
        label: "Trigger vibration scale",
        about: "Scales the title's 0x26 trigger vibration: off removes, 1 keeps, up to 2.",
        target: Target::DualSense { env: "LARP_DS_TRIGGER_VIBRATION", default: "1" },
        choices: &[c("off", 0.0), c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_VIBRATION"),
    },
    Setting {
        key: "ds_trigger_log",
        page: Page::Dualsense,
        label: "Log trigger effects",
        about: "Log the final encoded trigger effect bytes whenever they change.",
        target: Target::DualSense { env: "LARP_DS_TRIGGER_LOG", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_TRIGGER_LOG"),
    },
    Setting {
        key: "ds_crash_floor",
        page: Page::Dualsense,
        label: "Crash haptic threshold",
        about: "Raw SetRumble spike fraction that arms crash haptics; off disables.",
        target: Target::DualSense { env: "LARP_DS_CRASH_FLOOR", default: "off" },
        choices: &[c("off", 0.0), c("0.5", 0.5), c("0.6", 0.6), c("0.72", 0.72), c("0.8", 0.8), c("0.9", 0.9), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_CRASH_FLOOR"),
    },
    Setting {
        key: "ds_crash_classic",
        page: Page::Dualsense,
        label: "Crash classic motors",
        about: "Add the full-strength classic motor blast on a crash (even in vehicles).",
        target: Target::DualSense { env: "LARP_DS_CRASH_CLASSIC", default: "on" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_CRASH_CLASSIC"),
    },
    Setting {
        key: "ds_crash_coil_amp",
        page: Page::Dualsense,
        label: "Crash coil amplitude",
        about: "Pre-gain amplitude of the deep crash sine on the voice coils.",
        target: Target::DualSense { env: "LARP_DS_CRASH_COIL_AMP", default: "0.22" },
        choices: &[c("0", 0.0), c("0.1", 0.1), c("0.22", 0.22), c("0.3", 0.3), c("0.45", 0.45), c("0.6", 0.6), c("0.8", 0.8), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_CRASH_COIL_AMP"),
    },
    Setting {
        key: "ds_crash_classic_gain",
        page: Page::Dualsense,
        label: "Crash motor gain",
        about: "Multiplier for the classic motor half of the crash hybrid.",
        target: Target::DualSense { env: "LARP_DS_CRASH_CLASSIC_GAIN", default: "1" },
        choices: &[c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("1.65", 1.65), c("2", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_CRASH_CLASSIC_GAIN"),
    },
    Setting {
        key: "ds_crash_freq_start",
        page: Page::Dualsense,
        label: "Crash sweep start Hz",
        about: "Voice-coil crash sweep start frequency, in Hz.",
        target: Target::DualSense { env: "LARP_DS_CRASH_FREQ_START", default: "80" },
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("50", 50.0), c("60", 60.0), c("70", 70.0), c("80", 80.0), c("100", 100.0), c("120", 120.0), c("150", 150.0), c("200", 200.0)],
        when: When::Now,
        env: Some("LARP_DS_CRASH_FREQ_START"),
    },
    Setting {
        key: "ds_crash_freq_end",
        page: Page::Dualsense,
        label: "Crash sweep end Hz",
        about: "Voice-coil crash sweep end frequency, in Hz.",
        target: Target::DualSense { env: "LARP_DS_CRASH_FREQ_END", default: "36" },
        choices: &[c("10", 10.0), c("14", 14.0), c("20", 20.0), c("30", 30.0), c("36", 36.0), c("50", 50.0), c("70", 70.0)],
        when: When::Now,
        env: Some("LARP_DS_CRASH_FREQ_END"),
    },
    Setting {
        key: "ds_rumble_gain",
        page: Page::Dualsense,
        label: "Motor gain",
        about: "Scales both motors 1-8 on the PS5 rumble levels (1 = stock).",
        target: Target::DualSense { env: "LARP_DS_RUMBLE_GAIN", default: "1" },
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0), c("8", 8.0)],
        when: When::Now,
        env: Some("LARP_DS_RUMBLE_GAIN"),
    },
    Setting {
        key: "ds_mirror_motors",
        page: Page::Dualsense,
        label: "Mirror light to heavy",
        about: "Copy the light motor onto the heavy motor so light cues feel stronger.",
        target: Target::DualSense { env: "LARP_DS_MIRROR_MOTORS", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_MIRROR_MOTORS"),
    },
    Setting {
        key: "ds_rumble_shape",
        page: Page::Dualsense,
        label: "Shaped motor curve",
        about: "Use the shaped motor response: boosts light cues, damps mid band, keeps spikes.",
        target: Target::DualSense { env: "LARP_DS_RUMBLE_SHAPE", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_RUMBLE_SHAPE"),
    },
    Setting {
        key: "ds_gentle_rumble",
        page: Page::Dualsense,
        label: "Gentle light motor",
        about: "Small motor follows requested strength instead of the PS5 curve's ~42% floor.",
        target: Target::DualSense { env: "LARP_DS_GENTLE_RUMBLE", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_GENTLE_RUMBLE"),
    },
    Setting {
        key: "ds_vehicle_motor_mute",
        page: Page::Dualsense,
        label: "Mute motors in car",
        about: "Mute all classic motor rumble while in a vehicle; driving uses voice-coil haptics only.",
        target: Target::DualSense { env: "LARP_DS_VEHICLE_MOTOR_MUTE", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_VEHICLE_MOTOR_MUTE"),
    },
    Setting {
        key: "ds_vehicle_motor_floor",
        page: Page::Dualsense,
        label: "Vehicle motor floor",
        about: "In-vehicle raw motor floor: below this level reports are attenuated (0 off).",
        target: Target::DualSense { env: "LARP_DS_VEHICLE_MOTOR_FLOOR", default: "0" },
        choices: &[c("0", 0.0), c("0.08", 0.08), c("0.16", 0.16), c("0.2", 0.2), c("0.3", 0.3), c("0.5", 0.5)],
        when: When::Now,
        env: Some("LARP_DS_VEHICLE_MOTOR_FLOOR"),
    },
    Setting {
        key: "ds_vehicle_motor_atten",
        page: Page::Dualsense,
        label: "Vehicle motor atten.",
        about: "Multiplier applied to in-vehicle motor levels below the floor (1 no change).",
        target: Target::DualSense { env: "LARP_DS_VEHICLE_MOTOR_ATTEN", default: "1" },
        choices: &[c("0.1", 0.1), c("0.2", 0.2), c("0.35", 0.35), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_VEHICLE_MOTOR_ATTEN"),
    },
    Setting {
        key: "ds_vehicle_haptics_floor",
        page: Page::Dualsense,
        label: "Vehicle coil floor",
        about: "In-vehicle PadHaptics raw-peak floor: below this level blocks are attenuated (0 off).",
        target: Target::DualSense { env: "LARP_DS_HAPTICS_VEHICLE_FLOOR", default: "0" },
        choices: &[c("0", 0.0), c("0.02", 0.02), c("0.04", 0.04), c("0.06", 0.06), c("0.1", 0.1), c("0.2", 0.2)],
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_VEHICLE_FLOOR"),
    },
    Setting {
        key: "ds_vehicle_haptics_atten",
        page: Page::Dualsense,
        label: "Vehicle coil atten.",
        about: "Multiplier applied to in-vehicle PadHaptics blocks below the floor (1 no change).",
        target: Target::DualSense { env: "LARP_DS_HAPTICS_VEHICLE_ATTEN", default: "1" },
        choices: &[c("0.1", 0.1), c("0.2", 0.2), c("0.3", 0.3), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_VEHICLE_ATTEN"),
    },
    Setting {
        key: "ds_vehicle_scale",
        page: Page::Dualsense,
        label: "Vehicle coil scale",
        about: "Overall multiplier for in-vehicle voice-coil feedback (1 untouched).",
        target: Target::DualSense { env: "LARP_DS_VEHICLE_SCALE", default: "1" },
        choices: &[c("0.5", 0.5), c("0.6", 0.6), c("0.7", 0.7), c("0.8", 0.8), c("0.9", 0.9), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5)],
        when: When::Now,
        env: Some("LARP_DS_VEHICLE_SCALE"),
    },
    Setting {
        key: "ds_onfoot_motor_floor",
        page: Page::Dualsense,
        label: "On-foot motor floor",
        about: "On-foot raw motor floor: below this level classic motors are muted (0 off).",
        target: Target::DualSense { env: "LARP_DS_ONFOOT_MOTOR_FLOOR", default: "0" },
        choices: &[c("0", 0.0), c("0.2", 0.2), c("0.3", 0.3), c("0.5", 0.5), c("0.7", 0.7), c("0.9", 0.9)],
        when: When::Now,
        env: Some("LARP_DS_ONFOOT_MOTOR_FLOOR"),
    },
    Setting {
        key: "ds_onfoot_motor_atten",
        page: Page::Dualsense,
        label: "On-foot motor atten.",
        about: "Multiplier for on-foot classic motors above the floor (1 no change).",
        target: Target::DualSense { env: "LARP_DS_ONFOOT_MOTOR_ATTEN", default: "1" },
        choices: &[c("0", 0.0), c("0.1", 0.1), c("0.25", 0.25), c("0.35", 0.35), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_ONFOOT_MOTOR_ATTEN"),
    },
    Setting {
        key: "ds_haptics_gain_db",
        page: Page::Dualsense,
        label: "Haptics output dB",
        about: "Synthetic and haptics output gain in dB (-24 to 24; 20 matches PS5).",
        target: Target::DualSense { env: "LARP_HAPTICS_GAIN_DB", default: "20" },
        choices: &[c("-24", -24.0), c("-12", -12.0), c("0", 0.0), c("6", 6.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("20", 20.0), c("24", 24.0)],
        when: When::Now,
        env: Some("LARP_HAPTICS_GAIN_DB"),
    },
    Setting {
        key: "ds_haptics_log",
        page: Page::Dualsense,
        label: "Log haptics levels",
        about: "Log a haptics levels line every 5 seconds (starved frames, sync and SFX onsets).",
        target: Target::DualSense { env: "LARP_HAPTICS_LOG", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_HAPTICS_LOG"),
    },
    Setting {
        key: "ds_coil_bass",
        page: Page::Dualsense,
        label: "Coil bass from haptics",
        about: "Multiplier for the added low-frequency coil sine driven by PadHaptics peaks (0 off).",
        target: Target::DualSense { env: "LARP_DS_COIL_BASS", default: "0" },
        choices: &[c("0", 0.0), c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)],
        when: When::Now,
        env: Some("LARP_DS_COIL_BASS"),
    },
    Setting {
        key: "ds_coil_motor_amp",
        page: Page::Dualsense,
        label: "Coil drive from motors",
        about: "Multiplier for the added low-frequency coil sine driven by raw SetRumble levels (0 off).",
        target: Target::DualSense { env: "LARP_DS_COIL_MOTOR_AMP", default: "0" },
        choices: &[c("0", 0.0), c("0.1", 0.1), c("0.2", 0.2), c("0.3", 0.3), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_COIL_MOTOR_AMP"),
    },
    Setting {
        key: "ds_coil_freq",
        page: Page::Dualsense,
        label: "Coil sine Hz",
        about: "Frequency of the added low-frequency coil sine, in Hz.",
        target: Target::DualSense { env: "LARP_DS_COIL_FREQ", default: "50" },
        choices: &[c("5", 5.0), c("10", 10.0), c("18", 18.0), c("20", 20.0), c("30", 30.0), c("40", 40.0), c("50", 50.0), c("60", 60.0), c("80", 80.0), c("100", 100.0), c("120", 120.0)],
        when: When::Now,
        env: Some("LARP_DS_COIL_FREQ"),
    },
    Setting {
        key: "ds_gait_step",
        page: Page::Dualsense,
        label: "Gait footsteps",
        about: "Drive synthetic footsteps from the ped animation gait channels (exact sync).",
        target: Target::DualSense { env: "LARP_DS_GAIT_STEP", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_GAIT_STEP"),
    },
    Setting {
        key: "ds_step_pulse",
        page: Page::Dualsense,
        label: "Walk step amplitude",
        about: "Walking/jogging synthetic step pulse amplitude (0 off; pre-gain).",
        target: Target::DualSense { env: "LARP_DS_STEP_PULSE", default: "0" },
        choices: &[c("0", 0.0), c("0.005", 0.005), c("0.0075", 0.0075), c("0.01", 0.01), c("0.015", 0.015), c("0.02", 0.02), c("0.03", 0.03), c("0.04", 0.04), c("0.05", 0.05)],
        when: When::Now,
        env: Some("LARP_DS_STEP_PULSE"),
    },
    Setting {
        key: "ds_sprint_pulse",
        page: Page::Dualsense,
        label: "Sprint step amplitude",
        about: "Sprint synthetic step pulse amplitude (0 off; pre-gain).",
        target: Target::DualSense { env: "LARP_DS_SPRINT_PULSE", default: "0" },
        choices: &[c("0", 0.0), c("0.01", 0.01), c("0.02", 0.02), c("0.03", 0.03), c("0.04", 0.04), c("0.05", 0.05)],
        when: When::Now,
        env: Some("LARP_DS_SPRINT_PULSE"),
    },
    Setting {
        key: "ds_sprint_thresh",
        page: Page::Dualsense,
        label: "Sprint stick threshold",
        about: "Left-stick magnitude at or above which the sprint pulse is used.",
        target: Target::DualSense { env: "LARP_DS_SPRINT_THRESH", default: "0.75" },
        choices: &[c("0.5", 0.5), c("0.6", 0.6), c("0.7", 0.7), c("0.75", 0.75), c("0.8", 0.8), c("0.9", 0.9), c("1", 1.0)],
        when: When::Now,
        env: Some("LARP_DS_SPRINT_THRESH"),
    },
    Setting {
        key: "ds_step_freq",
        page: Page::Dualsense,
        label: "Step thump Hz",
        about: "Frequency of the synthetic footstep thump, in Hz.",
        target: Target::DualSense { env: "LARP_DS_STEP_FREQ", default: "50" },
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("50", 50.0), c("65", 65.0), c("80", 80.0), c("100", 100.0), c("120", 120.0)],
        when: When::Now,
        env: Some("LARP_DS_STEP_FREQ"),
    },
    Setting {
        key: "ds_step_thresh",
        page: Page::Dualsense,
        label: "Step stick threshold",
        about: "Left-stick magnitude at or above which steps fire.",
        target: Target::DualSense { env: "LARP_DS_STEP_THRESH", default: "0.2" },
        choices: &[c("0.1", 0.1), c("0.15", 0.15), c("0.2", 0.2), c("0.3", 0.3), c("0.4", 0.4), c("0.5", 0.5)],
        when: When::Now,
        env: Some("LARP_DS_STEP_THRESH"),
    },
    Setting {
        key: "ds_step_settle_ms",
        page: Page::Dualsense,
        label: "Step settle delay ms",
        about: "Delay after stopping before the final weight-transfer thump, in ms.",
        target: Target::DualSense { env: "LARP_DS_STEP_SETTLE_MS", default: "150" },
        choices: &[c("0", 0.0), c("50", 50.0), c("100", 100.0), c("150", 150.0), c("200", 200.0), c("250", 250.0), c("300", 300.0), c("500", 500.0)],
        when: When::Now,
        env: Some("LARP_DS_STEP_SETTLE_MS"),
    },
    Setting {
        key: "ds_step_settle_gain",
        page: Page::Dualsense,
        label: "Step settle gain",
        about: "Amplitude of the settle thump relative to the walking step pulse.",
        target: Target::DualSense { env: "LARP_DS_STEP_SETTLE_GAIN", default: "0.65" },
        choices: &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.65", 0.65), c("0.8", 0.8), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_STEP_SETTLE_GAIN"),
    },
    Setting {
        key: "ds_step_stereo",
        page: Page::Dualsense,
        label: "Stereo footsteps",
        about: "Pan each step thump to the actuator on that foot's side.",
        target: Target::DualSense { env: "LARP_DS_STEP_STEREO", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_STEP_STEREO"),
    },
    Setting {
        key: "ds_step_swap_lr",
        page: Page::Dualsense,
        label: "Swap step sides",
        about: "Swap left and right for stereo footsteps if the leg mapping is inverted.",
        target: Target::DualSense { env: "LARP_DS_STEP_SWAP_LR", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_STEP_SWAP_LR"),
    },
    Setting {
        key: "ds_step_sync",
        page: Page::Dualsense,
        label: "PadHaptics step sync",
        about: "Use PadHaptics onset peaks as the exact-sync footstep source instead of cadence.",
        target: Target::DualSense { env: "LARP_DS_STEP_SYNC", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_STEP_SYNC"),
    },
    Setting {
        key: "ds_sfx_step",
        page: Page::Dualsense,
        label: "SFX-Mix step detector",
        about: "Use the gameplay SFX-Mix onset detector as footstep fallback/sync source.",
        target: Target::DualSense { env: "LARP_DS_SFX_STEP", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_SFX_STEP"),
    },
    Setting {
        key: "ds_sfx_diag",
        page: Page::Dualsense,
        label: "Log SFX step blocks",
        about: "Log every SFX-Mix analysis block for footstep calibration.",
        target: Target::DualSense { env: "LARP_DS_SFX_DIAG", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_SFX_DIAG"),
    },
    Setting {
        key: "ds_sfx_floor",
        page: Page::Dualsense,
        label: "SFX step floor",
        about: "RMS floor for the SFX-Mix footstep onset detector.",
        target: Target::DualSense { env: "LARP_DS_SFX_FLOOR", default: "0.0015" },
        choices: &[c("0.0005", 0.0005), c("0.001", 0.001), c("0.0015", 0.0015), c("0.002", 0.002), c("0.005", 0.005), c("0.01", 0.01)],
        when: When::Now,
        env: Some("LARP_DS_SFX_FLOOR"),
    },
    Setting {
        key: "ds_sfx_ratio",
        page: Page::Dualsense,
        label: "SFX step rise ratio",
        about: "Required rise over the slow noise EMA for an SFX-Mix footstep onset.",
        target: Target::DualSense { env: "LARP_DS_SFX_RATIO", default: "1.6" },
        choices: &[c("1.2", 1.2), c("1.4", 1.4), c("1.6", 1.6), c("2", 2.0), c("3", 3.0)],
        when: When::Now,
        env: Some("LARP_DS_SFX_RATIO"),
    },
    Setting {
        key: "ds_footstep_boost",
        page: Page::Dualsense,
        label: "Footstep boost",
        about: "Boost quiet on-foot PadHaptics blocks 1-8 (1 off) for subtle footsteps.",
        target: Target::DualSense { env: "LARP_DS_FOOTSTEP_BOOST", default: "1" },
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)],
        when: When::Now,
        env: Some("LARP_DS_FOOTSTEP_BOOST"),
    },
    Setting {
        key: "ds_footstep_thresh",
        page: Page::Dualsense,
        label: "Footstep boost thresh",
        about: "Raw PadHaptics peak below which the footstep boost rises.",
        target: Target::DualSense { env: "LARP_DS_FOOTSTEP_THRESH", default: "0.08" },
        choices: &[c("0.02", 0.02), c("0.04", 0.04), c("0.08", 0.08), c("0.12", 0.12), c("0.2", 0.2), c("0.5", 0.5)],
        when: When::Now,
        env: Some("LARP_DS_FOOTSTEP_THRESH"),
    },
    Setting {
        key: "ds_rain",
        page: Page::Dualsense,
        label: "Rain haptics",
        about: "Soft random rain drops on the actuators, following the live local rain level; blocked under roofs and cover.",
        target: Target::DualSense { env: "LARP_DS_RAIN", default: "off" },
        choices: &[c("off", 0.0), c("light", 0.003), c("medium", 0.008), c("hard", 0.018)],
        when: When::Now,
        env: Some("LARP_DS_RAIN"),
    },
    Setting {
        key: "ds_rain_in_vehicle",
        page: Page::Dualsense,
        label: "Rain in vehicles",
        about: "Rain haptics in vehicles: off, open vehicles only (bikes, boats), or all.",
        target: Target::DualSense { env: "LARP_DS_RAIN_IN_VEHICLE", default: "open" },
        choices: &[c("off", 0.0), c("open", 1.0), c("all", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_RAIN_IN_VEHICLE"),
    },
    Setting {
        key: "ds_rain_look_up",
        page: Page::Dualsense,
        label: "Rain look-up boost",
        about: "Boost rain haptics while looking up: off, little (x1.5 above 15 deg) or high (x2 above 40 deg).",
        target: Target::DualSense { env: "LARP_DS_RAIN_LOOK_UP", default: "off" },
        choices: &[c("off", 0.0), c("little", 1.0), c("high", 2.0)],
        when: When::Now,
        env: Some("LARP_DS_RAIN_LOOK_UP"),
    },
    Setting {
        key: "ds_speaker",
        page: Page::Dualsense,
        label: "Controller speaker",
        about: "Play phone sounds and police radio on the DualSense speaker. Off sends them to the normal game output.",
        target: Target::DualSense { env: "LARP_DS_SPEAKER", default: "on" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_SPEAKER"),
    },
    Setting {
        key: "ds_rumble_log",
        page: Page::Dualsense,
        label: "Log rumble levels",
        about: "Log raw SetRumble levels with seat and gear-change diagnostics.",
        target: Target::DualSense { env: "LARP_DS_RUMBLE_LOG", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_RUMBLE_LOG"),
    },
    Setting {
        key: "ds_haptics_peak_log",
        page: Page::Dualsense,
        label: "Log haptics peaks",
        about: "Log PadHaptics peaks above 0.004 with seat (rate-limited).",
        target: Target::DualSense { env: "LARP_DS_HAPTICS_PEAK_LOG", default: "off" },
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_DS_HAPTICS_PEAK_LOG"),
    },
];

/// One of the selectable Graphics profiles (F10 -> Graphics). `values` lists the
/// options the profile changes; every other Graphics option goes back to its default.
pub struct GraphicsPreset {
    pub name: &'static str,
    pub values: &'static [(&'static str, f64)],
}

/// Graphics profiles offered on the Graphics page. PS5 Pro carries PR #3738's
/// values, Series X is the title's own (Series X) defaults, and Series S is the
/// console's own lowered profile.
pub const GRAPHICS_PRESETS: &[GraphicsPreset] = &[
    GraphicsPreset {
        name: "PS5 Pro",
        values: &[
            ("lighting_quality", 2.0),
            ("particle_quality", 2.0),
            ("subsurface_scatter_quality", 2.0),
            ("tessellation", 2.0),
            ("texture_quality", 2.0),
            ("volumetrics_quality", 1.0),
            ("water_quality", 2.0),
            ("async_compute_enabled", 0.0),
            ("damage_models_enabled", 1.0),
            ("decal_quality", 2.0),
            ("decoration_resolution_shift", 0.0),
            ("deepsurface_quality", 2.0),
            ("fur_display_quality", 2.0),
            ("hair_gpu_memory_budget", 2.0),
            ("hair_simulation_quality", 2.0),
            ("texture_streaming_quality", 1.0),
            ("ped_max_texture_quality", 2.0),
            ("ped_prop_max_texture_quality", 2.0),
            ("pom_quality", 2.0),
            ("shadow_alpha_shadow_quality", 2.0),
            ("shadow_alpha_tinted_shadows", 1.0),
            ("shadow_grass_shadows", 2.0),
            ("shadow_long_shadows", 1.0),
            ("shadow_particle_shadows", 1.0),
            ("tree_tessellation_enabled", 1.0),
            ("vehicle_max_texture_quality", 3.0),
            ("vehicle_hd_count", 2.0),
            ("volumetrics_lighting_quality", 1.0),
            ("volumetrics_raymarch_resolution_unclamped", 1.0),
            ("water_lighting_quality", 2.0),
            ("water_simulation_quality", 2.0),
            ("water_surface_wave_sim_quality", 2.0),
            ("weapon_max_texture_quality", 1.0),
            ("map_msaa", 1.0),
            ("vrs_enabled", 0.0),
            ("timecycle_quality", 1.0),
            ("bvh_quality", 3.0),
            ("rt_directional_shadows", 0.0),
            ("rt_lod_light_shadows", 1.0),
            ("rt_dynamic_shadows", 1.0),
            ("global_illumination_quality", 2.0),
            ("reflection_quality", 2.0),
            ("mirror_quality", 2.0),
            ("directional_shadow_quality", 2.0),
            ("local_shadow_quality", 2.0),
            ("shadow_soft_shadows", 2.0),
            ("directional_screen_space_shadow_quality", 2.0),
        ],
    },
    GraphicsPreset {
        name: "Series X",
        values: &[],
    },
    GraphicsPreset {
        name: "Series S",
        values: &[
            ("desired_fps", 30.0),
            ("directional_shadow_quality", 1.0),
            ("global_illumination_quality", 1.0),
            ("graphics_quality_preset", 0.0),
            ("lighting_quality", 1.0),
            ("local_shadow_quality", 0.0),
            ("mirror_quality", 2.0),
            ("particle_quality", 1.0),
            ("reflection_quality", 0.0),
            ("subsurface_scatter_quality", 1.0),
            ("tessellation", 0.0),
            ("texture_quality", 1.0),
            ("volumetrics_quality", 4.0),
            ("water_quality", 4.0),
            ("async_compute_enabled", 1.0),
            ("alpha_transmission", 2.0),
            ("bvh_quality", 0.0),
            ("damage_models_enabled", 1.0),
            ("decal_quality", 2.0),
            ("decoration_resolution_shift", 1.0),
            ("deepsurface_quality", 2.0),
            ("directional_screen_space_shadow_quality", 0.0),
            ("fur_display_quality", 1.0),
            ("grass_lod", 0.8),
            ("hair_gpu_memory_budget", 0.0),
            ("hair_simulation_quality", 0.0),
            ("lod_scale", 1.0),
            ("tex_lod_scale_global", 1.0),
            ("tex_lod_scale_mat_high", 0.25),
            ("tex_lod_scale_mat_med", 0.5),
            ("tex_lod_scale_mat_low", 1.0),
            ("tex_lod_scale_buildings", 1.0),
            ("tex_lod_scale_objects", 1.0),
            ("tex_lod_scale_hd", 1.0),
            ("tex_lod_scale_orphan_hd", 1.0),
            ("tex_lod_scale_lod", 2.0),
            ("tex_lod_scale_slod1", 4.0),
            ("tex_lod_scale_slod2", 8.0),
            ("tex_lod_scale_slod3", 16.0),
            ("tex_lod_scale_slod4", 32.0),
            ("small_cull_threshold", 1.0),
            ("max_tex_upgrades_per_frame", 5.0),
            ("texture_streaming_quality", 0.0),
            ("lens_flares_screen_res_div_exponent", 2.0),
            ("ped_max_texture_quality", 3.0),
            ("ped_prop_max_texture_quality", 3.0),
            ("pom_quality", 1.0),
            ("rt_directional_shadows", 0.0),
            ("rt_local_shadows", 0.0),
            ("rt_lod_light_shadows", 0.0),
            ("rt_dynamic_shadows", 1.0),
            ("shadow_alpha_shadow_quality", 0.0),
            ("shadow_alpha_tinted_shadows", 0.0),
            ("shadow_grass_shadows", 0.0),
            ("shadow_long_shadows", 0.0),
            ("shadow_particle_shadows", 1.0),
            ("shadow_soft_shadows", 2.0),
            ("sharpen_intensity", 1.0),
            ("ssro_sample_count", 2.0),
            ("transfer_queues_enabled", 1.0),
            ("tree_quality", 0.0),
            ("tree_tessellation_enabled", 0.0),
            ("imposter_quality", 0.0),
            ("vehicle_lod_bias", 0.0),
            ("vehicle_max_texture_quality", 1.0),
            ("vehicle_hd_count", 0.0),
            ("volumetrics_lighting_quality", 0.0),
            ("volumetrics_raymarch_resolution_unclamped", 0.0),
            ("water_lighting_quality", 2.0),
            ("water_reflection_res_x", 512.0),
            ("water_reflection_res_y", 256.0),
            ("water_reflection_ssr", 1.0),
            ("water_simulation_quality", 1.0),
            ("water_surface_wave_sim_quality", 1.0),
            ("water_tessellation_quality", 0.0),
            ("weapon_max_texture_quality", 0.0),
            ("world_height_shadow_quality", 0.0),
            ("map_msaa", 0.0),
            ("vrs_enabled", 0.0),
            ("timecycle_quality", 0.0),
            ("manual_mip_bias", -1.5),
        ],
    },
];

/// The recommended DualSense tune (owner's tuned settings, 2026-12-18):
/// maximum hard-crash blast while keeping light spikes out, the proven motor
/// gates, pronounced coil/rumble, 30 Hz footsteps and medium rain.
pub const DUALSENSE_RECOMMENDED: &[(&str, &str)] = &[
    ("ds_gear_click", "on"),
    ("ds_gear_strength", "8"),
    ("ds_gear_press_ms", "25"),
    ("ds_gear_release_ms", "70"),
    ("ds_gear_snap_ms", "45"),
    ("ds_gear_vib_ms", "65"),
    ("ds_gear_freq", "60"),
    ("ds_gear_suspend_ms", "0"),
    ("ds_trigger_resistance", "2"),
    ("ds_trigger_max", "8"),
    ("ds_trigger_vibration", "1"),
    ("ds_trigger_log", "off"),
    ("ds_crash_floor", "0.72"),
    ("ds_crash_classic", "on"),
    ("ds_crash_coil_amp", "1"),
    ("ds_crash_classic_gain", "2"),
    ("ds_crash_freq_start", "70"),
    ("ds_crash_freq_end", "20"),
    ("ds_rumble_gain", "5"),
    ("ds_mirror_motors", "on"),
    ("ds_rumble_shape", "off"),
    ("ds_gentle_rumble", "off"),
    ("ds_vehicle_motor_mute", "on"),
    ("ds_vehicle_motor_floor", "0.16"),
    ("ds_vehicle_motor_atten", "0.35"),
    ("ds_vehicle_haptics_floor", "0"),
    ("ds_vehicle_haptics_atten", "1"),
    ("ds_vehicle_scale", "1.25"),
    ("ds_onfoot_motor_floor", "0.5"),
    ("ds_onfoot_motor_atten", "0.35"),
    ("ds_haptics_gain_db", "24"),
    ("ds_haptics_log", "off"),
    ("ds_coil_bass", "2"),
    ("ds_coil_motor_amp", "0.75"),
    ("ds_coil_freq", "18"),
    ("ds_gait_step", "on"),
    ("ds_step_pulse", "0.02"),
    ("ds_sprint_pulse", "0.04"),
    ("ds_sprint_thresh", "0.75"),
    ("ds_step_freq", "30"),
    ("ds_step_thresh", "0.2"),
    ("ds_step_settle_ms", "200"),
    ("ds_step_settle_gain", "0.65"),
    ("ds_step_stereo", "on"),
    ("ds_step_swap_lr", "off"),
    ("ds_step_sync", "off"),
    ("ds_sfx_step", "on"),
    ("ds_sfx_diag", "off"),
    ("ds_sfx_floor", "0.0015"),
    ("ds_sfx_ratio", "1.6"),
    ("ds_footstep_boost", "1"),
    ("ds_footstep_thresh", "0.08"),
    ("ds_rain", "medium"),
    ("ds_rain_in_vehicle", "open"),
    ("ds_rain_look_up", "high"),
    ("ds_speaker", "off"),
    ("ds_rumble_log", "off"),
    ("ds_haptics_peak_log", "off"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: usize) -> usize {
        let mut lines = 1;
        let mut col = 0;
        for word in text.split_whitespace() {
            let w = word.chars().count();
            if col > 0 && col + 1 + w <= width {
                col += 1 + w;
            } else {
                if col > 0 {
                    lines += 1;
                }
                col = w;
            }
        }
        lines
    }

    #[test]
    fn resolution_offers_listed_and_patched_sizes_in_descending_order() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        let sizes: Vec<(u32, u32)> = def.choices.iter().map(|c| size_of(c.value)).collect();
        assert!(sizes.windows(2).all(|pair| pair[0] > pair[1]));
        for (w, h) in TITLE_SIZES {
            assert!(sizes.contains(&(w, h)), "{w}x{h}");
            assert!(title_lists(w, h));
        }
        for c in def.choices {
            let (w, h) = size_of(c.value);
            assert_eq!(c.text, format!("{w}x{h}"));
            assert_eq!(output_choice(&c.text.to_uppercase()), Some((w, h)));
            // Only offer unlisted sizes covered by the hosted patches.
            if !title_lists(w, h) {
                assert!(w * 10 == h * 16 || (w, h) == (3440, 1440), "{w}x{h}");
                assert!((640..=7680).contains(&w) && (360..=4320).contains(&h));
            }
        }
        assert_eq!(ui_plane(2560, 1600), (3840, 2400));
        assert_eq!(ui_plane(1920, 1200), (3840, 2400));
        assert_eq!(ui_plane(3840, 2400), (3878, 2424));
        assert_eq!(ui_plane(5120, 2160), (5171, 2182));
        assert_eq!(ui_plane(1920, 1080), (3840, 2160));
        assert_eq!(output_choice(" 2560x1600 "), Some((2560, 1600)));
        assert!(!title_lists(2560, 1600));
        assert_eq!(output_choice("3441x1440"), None);
    }

    #[test]
    fn ultrawide_preset_requests_the_any_resolution_patches_at_launch() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        assert!(def.at_launch());
        assert_eq!(def.env, Some("LARP_RESOLUTION"));
        let (w, h) = output_choice(" 3440X1440 ").unwrap();
        assert_eq!((w, h), (3440, 1440));
        assert!(!title_lists(w, h));
        assert_eq!(ui_plane(w, h), (5160, 2160));
    }

    #[test]
    fn native_mode_and_series_s_help_fit_the_menu() {
        let mode = SETTINGS.iter().find(|s| s.key == "upscaler_mode").unwrap();
        assert!(lines(mode.about, 74) <= 2);
        assert_eq!(mode.target.layer_default(), None);
        assert!(mode.about.contains("Series S defaults to Quality"));
        assert!(mode.about.contains("Series X to Performance"));
        assert!(mode.is_default_value("Auto") && mode.is_default_value("default"));
        assert!(!mode.is_default_value("performance"));
        assert!(!SETTINGS.iter().find(|s| s.key == "perf_alerts").unwrap().is_default_value("auto"));
        for size in ["1920x1080", "2560x1440"] {
            assert!(mode.about.contains(size));
            assert!(output_choice(size).is_some());
        }
        assert!(mode.choices.iter().any(|c| c.text == "native" && c.value == 1.0));
        assert!(mode.choices.iter().any(|c| c.text == "quality" && c.value == 2.0 / 3.0));
        assert!(mode.choices.iter().any(|c| c.text == "performance" && c.value == 0.5));
    }

    #[test]
    fn neural_rendering_is_opt_in_and_defaults_to_full_resolution() {
        assert_eq!(Target::NeuralRendering.layer_default(), Some("off"));
        let def = SETTINGS.iter().find(|s| s.key == "neural_rendering_scale").unwrap();
        assert_eq!(def.target, Target::NeuralRenderingScale);
        assert_eq!(def.target.layer_default(), Some("100%"));
        assert_eq!(def.choices, &[c("100%", 1.0), c("75%", 0.75), c("50%", 0.5), c("25%", 0.25)]);
    }

    #[test]
    fn rain_fix_is_a_live_override_with_an_editable_default() {
        let def = SETTINGS.iter().find(|s| s.key == "rain_fix").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::RainFix);
        assert_eq!(def.when, When::Now);
        assert_eq!(def.choices, SWITCH);
        assert_eq!(def.env, None, "the launcher must not lock the F10 switch");
        assert_eq!(def.target.layer_default(), Some("launcher"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
    }

    #[test]
    fn each_stick_has_a_live_sensitivity_and_curve_that_default_to_no_change() {
        for (key, target, choices, default) in [
            ("left_stick_sensitivity", Target::StickSensitivity(Stick::Left), STICK_SCALES, "100%"),
            ("left_stick_curve", Target::StickCurve(Stick::Left), STICK_CURVES, "linear"),
            ("right_stick_sensitivity", Target::StickSensitivity(Stick::Right), STICK_SCALES, "100%"),
            ("right_stick_curve", Target::StickCurve(Stick::Right), STICK_CURVES, "linear"),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            assert_eq!((def.page, def.target, def.when), (Page::Picture, target, When::Now), "{key}");
            assert_eq!(def.choices, choices, "{key}");
            assert_eq!(def.target.layer_default(), Some(default), "{key}");
            assert!(def.choices.iter().any(|c| c.text == default), "{key}");
            assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only(), "{key}");
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{key}");
        }
    }

    #[test]
    fn panel_scale_is_a_live_picture_setting() {
        let def = SETTINGS.iter().find(|s| s.key == "panel_scale").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::PanelScale);
        assert_eq!(def.target.layer_default(), Some("100%"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert_eq!(def.when, When::Now);
        assert_eq!(def.env, Some("LARP_PANEL_SCALE"));
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
        assert_eq!(def.choices.len(), 5);
        for (choice, percent) in def.choices.iter().zip([75, 100, 125, 150, 200]) {
            assert_eq!(choice.text, format!("{percent}%"));
            assert_eq!(choice.value, f64::from(percent) / 100.0);
        }
    }

    #[test]
    fn perf_alerts_is_a_live_settings_only_option_defaulting_to_auto() {
        let def = SETTINGS.iter().find(|s| s.key == "perf_alerts").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::PerfAlerts);
        assert_eq!(def.target.layer_default(), Some("auto"));
        assert_eq!(def.when, When::Now);
        assert_eq!(def.env, None, "settings.ini only: no launch variable, no cache key");
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{}", def.about);
        let texts: Vec<&str> = def.choices.iter().map(|c| c.text).collect();
        assert_eq!(texts, ["auto", "always", "off"]);
        let values: Vec<f64> = def.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, [1.0, 2.0, 0.0]);
        // The copy the in-game alerts point at.
        assert_eq!(def.label, "Perf Alerts");
        assert!(def.about.contains("F11") && !def.about.contains('\u{2014}'));
        // Next to the performance overlay's own option.
        let at = |key| SETTINGS.iter().position(|s| s.key == key).unwrap();
        assert_eq!(at("perf_alerts"), at("panel_scale") + 1);
    }

    #[test]
    fn hdr_picture_settings_are_live_and_fit_the_menu() {
        for (key, offset, first, last) in [
            ("hdr_peak_brightness", Some(0x484), 400.0, 4000.0),
            ("hdr_black_level", Some(0x488), 0.0, 100.0),
            ("hdr_brightness", Some(0x474), 0.0, 100.0),
            ("hdr_paper_white", None, 80.0, 500.0),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).expect(key);
            assert_eq!(def.page, Page::Picture, "{key}");
            assert_eq!(def.when, When::Now, "{key}");
            match offset {
                Some(at) => assert_eq!(def.target, field(at, Kind::U32), "{key}"),
                None => {
                    assert_eq!(def.target, Target::HdrPaperWhite);
                    assert!(!def.target.in_block());
                    assert_eq!(def.env, Some("LARP_HDR_PAPER_WHITE"));
                }
            }
            assert_eq!(def.choices.first().map(|c| c.value), Some(first), "{key}");
            assert_eq!(def.choices.last().map(|c| c.value), Some(last), "{key}");
            assert!(def.choices.windows(2).all(|w| w[0].value < w[1].value), "{key}");
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{key}: {}", def.about);
        }
        let hdr = SETTINGS.iter().position(|s| s.key == "hdr").unwrap();
        let keys: Vec<_> = SETTINGS[hdr + 1..hdr + 5].iter().map(|s| s.key).collect();
        assert_eq!(keys, ["hdr_peak_brightness", "hdr_black_level", "hdr_brightness", "hdr_paper_white"]);
    }

    #[test]
    fn frame_warp_is_a_live_f10_option_with_its_reach() {
        let warp = SETTINGS.iter().find(|s| s.key == "frame_warp").unwrap();
        assert_eq!(warp.page, Page::Picture);
        assert_eq!(warp.target.layer_default(), Some("off"));
        assert_eq!(warp.when, When::Now);
        assert!(!warp.target.in_block() && !warp.at_launch() && !warp.ini_only());
        // F10 draws the value at column 34 and two 74-column rows of help.
        assert!(warp.label.len() < 32 && lines(warp.about, 74) <= 2, "{}", warp.about);
        assert!(warp.about.starts_with("Experimental"));
        for needed in ["RTX", "nvngx_latewarp.dll", "upscaler", "DLSS FG", "not FSR/XeSS", "Off by default"] {
            assert!(warp.about.contains(needed), "{needed}");
        }
        let reach = SETTINGS.iter().find(|s| s.key == "frame_warp_reach").unwrap();
        assert_eq!(reach.page, Page::Picture);
        assert_eq!(reach.target, Target::FrameWarpReach);
        assert_eq!(reach.target.layer_default(), Some("1.9"));
        assert_eq!(reach.when, When::Now);
        assert_eq!(reach.env, Some("LARP_FRAME_WARP_MAX_DEG"));
        assert!(!reach.target.in_block() && !reach.at_launch() && !reach.ini_only());
        assert!(reach.label.len() < 32 && lines(reach.about, 74) <= 2, "{}", reach.about);
        let values: Vec<f64> = reach.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, [1.0, 1.5, 1.9, 2.5, 3.0, 4.0]);
        for choice in reach.choices {
            assert_eq!(choice.text.parse::<f64>().unwrap(), choice.value);
        }
        assert!(SETTINGS.iter().all(|s| !s.ini_only()));
    }

    #[test]
    fn every_key_is_in_the_table_once() {
        for (n, s) in SETTINGS.iter().enumerate() {
            assert!(SETTINGS[n + 1..].iter().all(|o| o.key != s.key), "{}", s.key);
            if let Some(env) = s.env {
                assert!(SETTINGS[n + 1..].iter().all(|o| o.env != Some(env)), "{env}");
            }
        }
    }

    #[test]
    fn graphics_presets_and_dualsense_recommendations_name_real_options() {
        assert_eq!(
            GRAPHICS_PRESETS.iter().map(|p| p.name).collect::<Vec<_>>(),
            ["PS5 Pro", "Series X", "Series S"]
        );
        let graphics: Vec<_> = SETTINGS.iter().filter(|s| s.page == Page::Untested).collect();
        for preset in GRAPHICS_PRESETS {
            let mut seen = std::collections::HashSet::new();
            for &(key, value) in preset.values {
                assert!(seen.insert(key), "{} repeats {key}", preset.name);
                let def = graphics.iter().find(|s| s.key == key)
                    .unwrap_or_else(|| panic!("{} names non-Graphics option {key}", preset.name));
                assert!(def.choices.iter().any(|c| (c.value - value).abs() < 1e-4),
                    "{}={value} is not a choice of {key}", preset.name);
            }
        }
        // Series S is the full Series S profile, not a partial overlay.
        let series_s = GRAPHICS_PRESETS.iter().find(|p| p.name == "Series S").unwrap();
        assert_eq!(series_s.values.len(), graphics.len());
        assert!(graphics.iter().all(|def| series_s.values.iter().any(|&(key, _)| key == def.key)));

        let dualsense: Vec<_> = SETTINGS.iter().filter(|s| s.page == Page::Dualsense).collect();
        assert_eq!(DUALSENSE_RECOMMENDED.len(), dualsense.len());
        for &(key, value) in DUALSENSE_RECOMMENDED {
            let def = dualsense.iter().find(|s| s.key == key)
                .unwrap_or_else(|| panic!("recommended names unknown DualSense option {key}"));
            let numeric = value.parse::<f64>().ok();
            assert!(
                def.choices.iter().any(|c| c.text.eq_ignore_ascii_case(value)
                    || numeric.is_some_and(|n| (c.value - n).abs() < 1e-4)),
                "recommended {key}={value} is not one of its choices"
            );
        }
        assert_eq!(
            DUALSENSE_RECOMMENDED.iter().map(|&(key, _)| key).collect::<std::collections::HashSet<_>>()
                .len(),
            dualsense.len()
        );
    }

    #[test]
    fn the_screen_effects_keep_the_titles_look_unless_asked() {
        let keys = ["depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze"];
        for key in keys {
            let s = SETTINGS.iter().find(|s| s.key == key).expect(key);
            assert!(matches!(s.target, Target::ScreenEffect(_)), "{key}");
            assert_eq!(s.page, Page::Picture, "{key}");
            assert_eq!(s.choices, SWITCH, "{key}");
            assert_eq!(s.target.layer_default(), Some("on"), "{key}");
            assert!(!s.target.in_block(), "{key}");
            assert!(!s.at_launch(), "{key}");
            assert!(matches!(s.when, When::Start(_)), "{key}");
            assert_eq!(s.env, Some(format!("LARP_{}", key.to_ascii_uppercase()).as_str()), "{key}");
            assert!(s.about.starts_with("Experimental"), "{key}");
            assert!(lines(s.about, 74) <= 2, "{key}: {}", s.about);
        }
    }
}
