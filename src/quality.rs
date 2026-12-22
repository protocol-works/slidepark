//! Render quality in the window: the presets, the device profile a preset is recommended from,
//! and the governor that steps the automatic choice down when frames stay slow.
//!
//! Everything here is plain data and pure functions. The shell applies the settings to the
//! viewport pool and to each frame's post-processing; [`host_hints`] is the only part that
//! reads the platform. Headless captures and tests use [`Quality::default`], the full look,
//! unless asked for a preset, so screenshots never depend on the machine.

use relic::prelude::{PostProcessConfig, TextureBudget};
use relic::wgpu;

mod temporal;
pub use temporal::{MOTION_FEEDBACK, Rendering, TemporalAa, TemporalChoice};

/// A named set of [`QualitySettings`], from cheapest to the full look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityPreset {
    /// Lower resolution and only the cheap post effects.
    Low,
    /// Most of the look at a reduced resolution.
    Balanced,
    /// Everything each scene asks for, at full resolution with 4x MSAA.
    High,
}

impl QualityPreset {
    /// Every preset, cheapest first.
    pub const ALL: [Self; 3] = [Self::Low, Self::Balanced, Self::High];

    /// The preset's name, as the pause panel shows it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Balanced => "Balanced",
            Self::High => "High",
        }
    }

    /// Reads a preset name as `--quality` and the page's `?quality=` spell it.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|preset| preset.label().eq_ignore_ascii_case(name.trim()))
    }

    /// The next cheaper preset, if there is one.
    pub const fn lower(self) -> Option<Self> {
        match self {
            Self::High => Some(Self::Balanced),
            Self::Balanced => Some(Self::Low),
            Self::Low => None,
        }
    }

    /// What the preset sets.
    pub const fn settings(self) -> QualitySettings {
        match self {
            Self::Low => QualitySettings {
                render_scale: 0.6,
                upscaled_scale: 0.5,
                max_texture_dim: Some(1024),
                msaa: false,
                bloom: false,
                lens_flare: false,
                ssao: false,
                ssao_quarter_res: false,
                vbgi: false,
                ssr: false,
                light_shafts: false,
                contact_shadows: false,
                depth_of_field: false,
            },
            Self::Balanced => QualitySettings {
                render_scale: 0.8,
                upscaled_scale: 0.67,
                max_texture_dim: None,
                msaa: false,
                bloom: true,
                lens_flare: false,
                ssao: true,
                ssao_quarter_res: true,
                vbgi: false,
                ssr: false,
                light_shafts: true,
                contact_shadows: false,
                depth_of_field: false,
            },
            Self::High => QualitySettings {
                render_scale: 1.0,
                upscaled_scale: 1.0,
                max_texture_dim: None,
                msaa: true,
                bloom: true,
                lens_flare: true,
                ssao: true,
                ssao_quarter_res: false,
                vbgi: true,
                ssr: true,
                light_shafts: true,
                contact_shadows: true,
                depth_of_field: true,
            },
        }
    }
}

/// What the quality presets switch. The post effects mask what a scene asks for: an effect
/// draws when both the scene and these settings have it on. Tone mapping, film grain and the
/// vignette are the park's look rather than a cost, so no preset touches them; how edges are
/// smoothed is the player's [`TemporalAa`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualitySettings {
    /// Fraction of the scene's pixel budget it renders at, on each axis, stretched to the view.
    pub render_scale: f32,
    /// The render scale while TAA upscales: lower than [`Self::render_scale`], since the
    /// resolve rebuilds the full resolution from the jittered frames instead of stretching.
    pub upscaled_scale: f32,
    /// Maximum width or height (in texels) of uploaded 2D scene textures (`None` = full
    /// resolution). Capped to `1024` on `Low` to save VRAM and bandwidth.
    ///
    /// In the browser this alone does nothing: the GPU holds the only copy of the textures, which
    /// cannot be made smaller. A page that starts on `Low` ([`starting_preset`]) decodes them
    /// smaller instead ([`crate::assets::shrink::TextureSize`]); a change to or from `Low` later
    /// leaves them as they are until the page is loaded again.
    pub max_texture_dim: Option<u32>,
    /// 4x MSAA on the scene pass while TAA is off (SMAA smooths edges either way). TAA
    /// resolves the edges itself, so with it on the scene pass is drawn once per pixel.
    pub msaa: bool,
    /// Bloom around bright light.
    pub bloom: bool,
    /// Subtle golden-hour anamorphic lens flare and chromatic ghosts.
    pub lens_flare: bool,
    /// Screen-space ambient occlusion.
    pub ssao: bool,
    /// Run SSAO at quarter resolution (with temporal reprojection) on lower presets.
    pub ssao_quarter_res: bool,
    /// Visibility-bitmask screen-space global illumination (1-bounce colored GI + bent normals).
    pub vbgi: bool,
    /// Screen-space reflections on wet floors and water.
    pub ssr: bool,
    /// Volumetric light shafts.
    pub light_shafts: bool,
    /// Screen-space contact shadows.
    pub contact_shadows: bool,
    /// Depth of field.
    pub depth_of_field: bool,
}

impl QualitySettings {
    /// The preset these settings equal.
    pub fn preset(&self) -> Option<QualityPreset> {
        QualityPreset::ALL
            .into_iter()
            .find(|preset| preset.settings() == *self)
    }

    /// GPU texture residency budget for this preset.
    pub const fn texture_budget(&self) -> TextureBudget {
        TextureBudget {
            max_texture_dim: self.max_texture_dim,
        }
    }

    /// `post` with the effects these settings switch off removed.
    pub fn mask(&self, mut post: PostProcessConfig) -> PostProcessConfig {
        post.bloom.enabled &= self.bloom;
        post.lens_flare.enabled &= self.lens_flare;
        post.ssao.enabled &= self.ssao;
        post.ssao.quarter_res |= self.ssao_quarter_res;
        post.ssao.vbgi &= self.vbgi;
        post.ssr.enabled &= self.ssr;
        post.light_shafts.enabled &= self.light_shafts;
        post.contact_shadows.enabled &= self.contact_shadows;
        post.bokeh.enabled &= self.depth_of_field;
        post
    }
}

/// The kind of GPU the game is drawing on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuClass {
    /// A discrete graphics card.
    Discrete,
    /// Apple silicon: an integrated GPU by type, a discrete one by speed.
    Apple,
    /// A GPU sharing the processor's memory.
    Integrated,
    /// A CPU rasterizer (llvmpipe, SwiftShader, WARP, a browser's fallback adapter).
    Software,
    /// Nothing says.
    Unknown,
}

impl GpuClass {
    /// The class as the pause panel names it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Discrete => "discrete GPU",
            Self::Apple => "Apple GPU",
            Self::Integrated => "integrated GPU",
            Self::Software => "software renderer",
            Self::Unknown => "GPU",
        }
    }
}

/// What the platform says about the device beside the GPU adapter: the browser page fills
/// this in (`web/index.html`); a native build knows only its target and core count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostHints {
    /// A phone or tablet.
    pub mobile: bool,
    /// Logical processor cores.
    pub cores: Option<u32>,
    /// Device memory in gigabytes, as the browser rounds it.
    pub memory_gb: Option<f32>,
    /// GPU vendor and model as the browser names them (lowercase, often empty).
    pub gpu_vendor: String,
    /// See `gpu_vendor`.
    pub gpu_model: String,
    /// The browser picked its fallback (CPU) adapter.
    pub software: bool,
}

/// Everything a preset is recommended from.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceProfile {
    /// The GPU's class.
    pub gpu: GpuClass,
    /// Adapter name for the pause panel; empty when nothing reports one.
    pub name: String,
    /// A phone or tablet.
    pub mobile: bool,
    /// Logical processor cores.
    pub cores: Option<u32>,
    /// Device memory in gigabytes.
    pub memory_gb: Option<f32>,
}

impl DeviceProfile {
    /// Combines the adapter's own report with `hints`. The adapter wins where it says
    /// something; a browser's adapter usually says little, and there the page's vendor string
    /// decides.
    pub fn classify(device_type: wgpu::DeviceType, adapter_name: &str, hints: &HostHints) -> Self {
        let name = if adapter_name.trim().is_empty() {
            format!("{} {}", hints.gpu_vendor, hints.gpu_model)
                .trim()
                .to_owned()
        } else {
            adapter_name.trim().to_owned()
        };
        let lower = name.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
        let gpu = if hints.software
            || device_type == wgpu::DeviceType::Cpu
            || has(&[
                "llvmpipe",
                "swiftshader",
                "softpipe",
                "software",
                "basic render",
            ]) {
            GpuClass::Software
        } else if has(&["apple"]) {
            GpuClass::Apple
        } else {
            match device_type {
                wgpu::DeviceType::DiscreteGpu => GpuClass::Discrete,
                wgpu::DeviceType::IntegratedGpu => GpuClass::Integrated,
                _ if has(&["nvidia", "geforce", "radeon rx", "amd"]) => GpuClass::Discrete,
                _ if has(&[
                    "intel", "qualcomm", "adreno", "arm", "mali", "powervr", "img",
                ]) =>
                {
                    GpuClass::Integrated
                }
                _ => GpuClass::Unknown,
            }
        };
        Self {
            gpu,
            name,
            mobile: hints.mobile,
            cores: hints.cores,
            memory_gb: hints.memory_gb,
        }
    }

    /// The preset this device starts on. It errs toward the cheaper one where the profile
    /// says little, because the governor only ever steps down.
    pub fn recommended(&self) -> QualityPreset {
        if self.gpu == GpuClass::Software {
            return QualityPreset::Low;
        }
        if self.mobile {
            let weak =
                self.cores.is_some_and(|c| c <= 4) || self.memory_gb.is_some_and(|m| m <= 4.0);
            return if weak {
                QualityPreset::Low
            } else {
                QualityPreset::Balanced
            };
        }
        match self.gpu {
            GpuClass::Discrete | GpuClass::Apple => QualityPreset::High,
            GpuClass::Unknown if self.cores.is_some_and(|c| c >= 8) => QualityPreset::High,
            _ => QualityPreset::Balanced,
        }
    }

    /// One line for the pause panel: `Apple M2 Pro · Apple GPU`, `Mobile · integrated GPU`.
    pub fn summary(&self) -> String {
        let kind = if self.mobile { "Mobile" } else { "Desktop" };
        if self.name.is_empty() {
            format!("{kind} · {}", self.gpu.label())
        } else {
            format!("{} · {}", self.name, self.gpu.label())
        }
    }
}

/// The preset the browser starts on, as far as it is known before there is a GPU device: the one
/// asked for, or what `hints` recommend.
pub fn starting_preset(asked: Option<QualityPreset>, hints: &HostHints) -> QualityPreset {
    asked.unwrap_or_else(|| {
        DeviceProfile::classify(wgpu::DeviceType::Other, "", hints).recommended()
    })
}

/// Counts slow frames over a window and reports when most of it was slow.
///
/// A frame is slow below about 36 frames a second: a game wants 60, and a display or a
/// power-saving mode that caps at 30 should not drop the look for nothing... unless the frames
/// really are that slow. Gaps longer than a quarter second (a hidden tab, a change of scene,
/// a pipeline compiling) are not frames at all and are skipped. After any change the governor
/// waits [`Governor::SETTLE`] frames before it counts again, so a step down is judged on the
/// frames it gives, and it never steps up by itself, so it cannot swing back and forth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Governor {
    settle: u16,
    seen: u16,
    slow: u16,
}

impl Governor {
    /// Frames in one judgement.
    pub const WINDOW: u16 = 180;
    /// Slow frames out of [`Self::WINDOW`] that call for a step down.
    pub const SLOW_SHARE: u16 = 135;
    /// A frame longer than this is slow, seconds.
    pub const SLOW_DT: f32 = 1.0 / 36.0;
    /// A gap longer than this is not a frame, seconds.
    pub const GAP_DT: f32 = 0.25;
    /// Frames ignored after a change, while caches and pipelines warm up.
    pub const SETTLE: u16 = 120;

    /// Starts over, waiting [`Self::SETTLE`] frames first.
    pub fn reset(&mut self) {
        *self = Self {
            settle: Self::SETTLE,
            seen: 0,
            slow: 0,
        };
    }

    /// Records a frame that took `dt` seconds. Returns `true` when a window just ended with
    /// most of its frames slow; the next window starts empty either way.
    pub fn observe(&mut self, dt: f32) -> bool {
        if !(dt > 0.0 && dt <= Self::GAP_DT) {
            return false;
        }
        if self.settle > 0 {
            self.settle -= 1;
            return false;
        }
        self.seen += 1;
        self.slow += u16::from(dt > Self::SLOW_DT);
        if self.seen < Self::WINDOW {
            return false;
        }
        let struggling = self.slow >= Self::SLOW_SHARE;
        *self = Self::default();
        struggling
    }
}

/// Who decides the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityMode {
    /// The device's recommended preset, stepped down by the governor while frames stay slow.
    Auto,
    /// A preset the player (or `--quality`) picked.
    Manual,
}

/// The window's quality state: the settings in force, how they were chosen, and the player's
/// temporal anti-aliasing, which no preset change touches.
#[derive(Clone, Debug, PartialEq)]
pub struct Quality {
    mode: QualityMode,
    settings: QualitySettings,
    temporal: TemporalChoice,
    profile: Option<DeviceProfile>,
    governor: Governor,
}

impl Default for Quality {
    /// The full look, fixed: what headless captures and tests get.
    fn default() -> Self {
        Self::fixed(QualityPreset::High)
    }
}

impl Quality {
    /// `preset`, kept until the player changes it.
    pub fn fixed(preset: QualityPreset) -> Self {
        Self {
            mode: QualityMode::Manual,
            settings: preset.settings(),
            temporal: TemporalChoice::Automatic,
            profile: None,
            governor: Governor::default(),
        }
    }

    /// The same, drawn as `temporal` chooses.
    #[must_use]
    pub fn with_temporal(mut self, temporal: TemporalChoice) -> Self {
        self.temporal = temporal;
        self
    }

    /// `preset`, or automatic for `None`.
    pub fn chosen(preset: Option<QualityPreset>) -> Self {
        preset.map_or_else(Self::auto, Self::fixed)
    }

    /// Automatic: the full look until [`Self::detect`] has a device to recommend from.
    pub fn auto() -> Self {
        Self {
            mode: QualityMode::Auto,
            ..Self::fixed(QualityPreset::High)
        }
    }

    /// How the settings are chosen.
    pub const fn mode(&self) -> QualityMode {
        self.mode
    }

    /// The settings in force.
    pub const fn settings(&self) -> &QualitySettings {
        &self.settings
    }

    /// How edges are smoothed in a view of `output` pixels under a `budget` of pixels
    /// ([`TemporalChoice::resolve`]).
    pub const fn temporal(&self, output: (u32, u32), budget: u32) -> TemporalAa {
        self.temporal.resolve(output, budget)
    }

    /// The player picks how edges are smoothed; the preset and the governor carry on as they
    /// were.
    pub fn set_temporal(&mut self, temporal: TemporalAa) {
        self.temporal = TemporalChoice::Picked(temporal);
    }

    /// What the next frame of a view of `output` pixels is drawn with, under a `budget` of
    /// pixels.
    pub const fn rendering(&self, output: (u32, u32), budget: u32) -> Rendering {
        Rendering {
            settings: self.settings,
            temporal: self.temporal(output, budget),
        }
    }

    /// The device, once detected.
    pub const fn profile(&self) -> Option<&DeviceProfile> {
        self.profile.as_ref()
    }

    /// Records the device. In automatic mode this picks its recommended preset.
    pub fn detect(&mut self, profile: DeviceProfile) {
        if self.mode == QualityMode::Auto {
            self.settings = profile.recommended().settings();
        }
        self.profile = Some(profile);
        self.governor.reset();
    }

    /// Picks `preset`, or `None` for automatic (the device's recommendation).
    pub fn choose(&mut self, preset: Option<QualityPreset>) {
        match preset {
            Some(preset) => {
                self.mode = QualityMode::Manual;
                self.settings = preset.settings();
            }
            None => {
                self.mode = QualityMode::Auto;
                if let Some(profile) = &self.profile {
                    self.settings = profile.recommended().settings();
                }
            }
        }
        self.governor.reset();
    }

    /// Restarts the governor's settle window (for example after a scene switch whose first
    /// frames may compile unseen pipelines).
    pub fn reset_governor(&mut self) {
        self.governor.reset();
    }

    /// Feeds a frame time to the governor. In automatic mode a window of mostly slow frames
    /// steps down to the next cheaper preset; returns whether the settings changed.
    pub fn observe_frame(&mut self, dt: f32) -> bool {
        if self.mode != QualityMode::Auto || !self.governor.observe(dt) {
            return false;
        }
        let Some(lower) = self.settings.preset().and_then(QualityPreset::lower) else {
            return false;
        };
        self.settings = lower.settings();
        self.governor.reset();
        true
    }

    /// `Auto · Balanced` or `High`.
    pub fn label(&self) -> String {
        let preset = self
            .settings
            .preset()
            .map_or("Custom", QualityPreset::label);
        match self.mode {
            QualityMode::Auto => format!("Auto · {preset}"),
            QualityMode::Manual => preset.to_owned(),
        }
    }
}

/// Most pixels the browser build renders the scene at, as a width and height whose product is
/// the budget: 1600 x 900 on a computer; on a phone or tablet 1280 x 720, because their screens
/// pack three or more pixels into each point and their GPUs could not fill them all. The
/// preset's render scale applies on top, so a phone on Balanced draws about 0.6 megapixels
/// however dense its screen. The HUD is still drawn at the screen's full resolution.
pub const fn web_pixel_budget(mobile: bool) -> (u32, u32) {
    if mobile { (1280, 720) } else { (1600, 900) }
}

/// What a native build knows about its host beside the adapter.
#[cfg(not(target_arch = "wasm32"))]
pub fn host_hints() -> HostHints {
    HostHints {
        mobile: cfg!(any(target_os = "ios", target_os = "android")),
        cores: std::thread::available_parallelism()
            .ok()
            .and_then(|n| u32::try_from(n.get()).ok()),
        ..HostHints::default()
    }
}

/// A field of `globalThis.SLIDEPARK_DEVICE`, which the page fills in before it starts the
/// game (`web/index.html`).
#[cfg(target_arch = "wasm32")]
pub(crate) fn device_field(name: &str) -> Option<wasm_bindgen::JsValue> {
    let device = js_sys::Reflect::get(&js_sys::global(), &"SLIDEPARK_DEVICE".into()).ok()?;
    if !device.is_object() {
        return None;
    }
    js_sys::Reflect::get(&device, &name.into()).ok()
}

/// What the browser page learned about the device.
#[cfg(target_arch = "wasm32")]
pub fn host_hints() -> HostHints {
    let number = |name: &str| {
        device_field(name)
            .and_then(|v| v.as_f64())
            .filter(|n| *n > 0.0)
    };
    let string = |name: &str| {
        device_field(name)
            .and_then(|v| v.as_string())
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let flag = |name: &str| {
        device_field(name)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    };
    HostHints {
        mobile: flag("mobile"),
        cores: number("cores").map(|n| n as u32),
        memory_gb: number("memoryGb").map(|n| n as f32),
        gpu_vendor: string("vendor"),
        gpu_model: string("model"),
        software: flag("software"),
    }
}

/// The quality the page's address asked for: `?quality=low|balanced|high|auto`. `None` when
/// it asked for nothing (automatic), `Some(None)` for `auto`.
#[cfg(target_arch = "wasm32")]
pub fn host_choice() -> Option<Option<QualityPreset>> {
    let name = device_field("quality").and_then(|v| v.as_string())?;
    if name.trim().eq_ignore_ascii_case("auto") {
        return Some(None);
    }
    QualityPreset::parse(&name).map(Some)
}

/// The temporal anti-aliasing the page's address asked for: `?taa=off|native|upscaled`.
#[cfg(target_arch = "wasm32")]
pub fn host_temporal() -> TemporalChoice {
    device_field("taa")
        .and_then(|v| v.as_string())
        .and_then(|name| TemporalAa::parse(&name))
        .map_or(TemporalChoice::Automatic, TemporalChoice::Picked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hints() -> HostHints {
        HostHints {
            cores: Some(10),
            ..HostHints::default()
        }
    }

    #[test]
    fn presets_parse_by_name_and_step_down_in_order() {
        assert_eq!(
            QualityPreset::parse(" balanced "),
            Some(QualityPreset::Balanced)
        );
        assert_eq!(QualityPreset::parse("ultra"), None);
        assert_eq!(QualityPreset::High.lower(), Some(QualityPreset::Balanced));
        assert_eq!(QualityPreset::Low.lower(), None);
        for preset in QualityPreset::ALL {
            assert_eq!(preset.settings().preset(), Some(preset));
        }
    }

    #[test]
    fn presets_and_the_governor_leave_the_temporal_choice_alone() {
        let mut quality = Quality::auto().with_temporal(TemporalChoice::Picked(TemporalAa::Native));
        let (view, budget) = ((3840, 2160), 1600 * 900);
        quality.detect(DeviceProfile::classify(
            wgpu::DeviceType::DiscreteGpu,
            "Test GPU",
            &hints(),
        ));
        let frames = u32::from(Governor::SETTLE + Governor::WINDOW);
        for _ in 0..frames {
            quality.observe_frame(1.0 / 20.0);
        }
        assert_eq!(quality.settings().preset(), Some(QualityPreset::Balanced));
        assert_eq!(quality.temporal(view, budget), TemporalAa::Native);
        quality.choose(Some(QualityPreset::Low));
        assert_eq!(quality.temporal(view, budget), TemporalAa::Native);
        quality.set_temporal(TemporalAa::Upscaled);
        assert_eq!(quality.settings().preset(), Some(QualityPreset::Low));
        assert_eq!(quality.label(), "Low");
        // Picked, upscaling holds even on a display far denser than the budget.
        assert_eq!(quality.rendering(view, budget).render_scale(), 0.5);
    }

    #[test]
    fn high_leaves_a_scene_as_authored_and_low_keeps_only_the_look() {
        let mut post = crate::look::with_contact_shadows(crate::look::with_wet_reflections(
            crate::look::with_shafts(crate::look::base(), 0.5, 0.03),
            0.4,
        ));
        post.bokeh.enabled = true;
        assert_eq!(QualityPreset::High.settings().mask(post), post);
        let low = QualityPreset::Low.settings().mask(post);
        assert!(!low.bloom.enabled && !low.ssao.enabled && !low.ssr.enabled);
        assert!(!low.light_shafts.enabled && !low.contact_shadows.enabled && !low.bokeh.enabled);
        // The look is not a cost: tone mapping, SMAA, grain and vignette stay.
        assert_eq!(low.tone_mapping, post.tone_mapping);
        assert_eq!(low.smaa, post.smaa);
        assert_eq!(low.film_grain, post.film_grain);
        assert_eq!(low.vignette, post.vignette);
    }

    #[test]
    fn devices_are_classified_from_the_adapter_or_the_page() {
        let apple = DeviceProfile::classify(wgpu::DeviceType::IntegratedGpu, "Apple M2", &hints());
        assert_eq!(apple.gpu, GpuClass::Apple);
        assert_eq!(apple.recommended(), QualityPreset::High);
        let intel = DeviceProfile::classify(
            wgpu::DeviceType::IntegratedGpu,
            "Intel(R) UHD Graphics 620",
            &hints(),
        );
        assert_eq!(intel.recommended(), QualityPreset::Balanced);
        let soft = DeviceProfile::classify(wgpu::DeviceType::Cpu, "llvmpipe", &hints());
        assert_eq!(soft.recommended(), QualityPreset::Low);
        // A browser's adapter names nothing: the page's vendor string decides.
        let page = HostHints {
            gpu_vendor: "nvidia".into(),
            gpu_model: "ampere".into(),
            ..hints()
        };
        let web = DeviceProfile::classify(wgpu::DeviceType::Other, "", &page);
        assert_eq!(web.gpu, GpuClass::Discrete);
        assert_eq!(web.summary(), "nvidia ampere · discrete GPU");
        let phone = HostHints {
            mobile: true,
            cores: Some(4),
            ..HostHints::default()
        };
        let phone = DeviceProfile::classify(wgpu::DeviceType::Other, "", &phone);
        assert_eq!(phone.recommended(), QualityPreset::Low);
    }

    #[test]
    fn phones_start_on_low_or_balanced_whatever_their_gpu() {
        // What an iPhone's Safari tells the page: an Apple GPU, which on a computer means High.
        let iphone = HostHints {
            mobile: true,
            cores: Some(4),
            gpu_vendor: "apple".into(),
            gpu_model: "common-3".into(),
            ..HostHints::default()
        };
        let iphone = DeviceProfile::classify(wgpu::DeviceType::Other, "", &iphone);
        assert_eq!(iphone.gpu, GpuClass::Apple);
        assert_eq!(iphone.recommended(), QualityPreset::Low);
        // A recent Android phone: eight cores and eight gigabytes, an Adreno GPU.
        let android = HostHints {
            mobile: true,
            cores: Some(8),
            memory_gb: Some(8.0),
            gpu_vendor: "qualcomm".into(),
            gpu_model: "adreno-700".into(),
            ..HostHints::default()
        };
        let android = DeviceProfile::classify(wgpu::DeviceType::Other, "", &android);
        assert_eq!(android.recommended(), QualityPreset::Balanced);
        // An iPad says it is a Mac; the page counts its touch points and says mobile.
        let ipad = HostHints {
            mobile: true,
            cores: Some(8),
            gpu_vendor: "apple".into(),
            ..HostHints::default()
        };
        let ipad = DeviceProfile::classify(wgpu::DeviceType::Other, "", &ipad);
        assert_eq!(ipad.recommended(), QualityPreset::Balanced);
        // And they render fewer pixels to start with.
        let (w, h) = web_pixel_budget(true);
        let (dw, dh) = web_pixel_budget(false);
        assert!(w * h < dw * dh * 2 / 3);
    }

    #[test]
    fn the_governor_waits_then_steps_down_one_preset_per_slow_window() {
        let mut quality = Quality::auto();
        quality.detect(DeviceProfile::classify(
            wgpu::DeviceType::DiscreteGpu,
            "Test GPU",
            &hints(),
        ));
        assert_eq!(quality.settings().preset(), Some(QualityPreset::High));
        let slow = 1.0 / 25.0;
        let frames_to_step = u32::from(Governor::SETTLE + Governor::WINDOW);
        let changes = (0..frames_to_step)
            .filter(|_| quality.observe_frame(slow))
            .count();
        assert_eq!(changes, 1);
        assert_eq!(quality.settings().preset(), Some(QualityPreset::Balanced));
        // Right after a step, nothing is judged until the settle time has passed.
        for _ in 0..Governor::SETTLE {
            assert!(!quality.observe_frame(slow));
        }
        // Gaps are not frames, fast frames are not slow, and it never steps back up.
        for _ in 0..1000 {
            assert!(!quality.observe_frame(0.5));
            assert!(!quality.observe_frame(1.0 / 60.0));
        }
        assert_eq!(quality.settings().preset(), Some(QualityPreset::Balanced));
        // A window that is only partly slow keeps the preset.
        for i in 0..u32::from(Governor::WINDOW) * 3 {
            let dt = if i % 2 == 0 { slow } else { 1.0 / 60.0 };
            assert!(!quality.observe_frame(dt));
        }
        // Resetting the governor on a scene switch clears accumulated slow frames and
        // restarts the settle window.
        for _ in 0..u32::from(Governor::WINDOW - 1) {
            assert!(!quality.observe_frame(slow));
        }
        quality.reset_governor();
        for _ in 0..u32::from(Governor::SETTLE + Governor::WINDOW - 1) {
            assert!(!quality.observe_frame(slow));
        }
        assert_eq!(quality.settings().preset(), Some(QualityPreset::Balanced));
    }

    #[test]
    fn a_chosen_preset_is_kept_and_auto_returns_to_the_recommendation() {
        let mut quality = Quality::auto();
        let device = DeviceProfile::classify(wgpu::DeviceType::IntegratedGpu, "Intel", &hints());
        quality.detect(device);
        assert_eq!(quality.label(), "Auto · Balanced");
        quality.choose(Some(QualityPreset::High));
        assert_eq!(quality.mode(), QualityMode::Manual);
        for _ in 0..2000 {
            assert!(!quality.observe_frame(0.1));
        }
        assert_eq!(quality.label(), "High");
        quality.choose(None);
        assert_eq!(quality.label(), "Auto · Balanced");
        assert_eq!(
            Quality::default().settings(),
            &QualityPreset::High.settings()
        );
    }
}
