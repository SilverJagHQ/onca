use gtk::glib;
use std::fs;
use std::path::PathBuf;

pub const MIN_RENDER_SCALE: f32 = 0.50;
pub const MAX_RENDER_SCALE: f32 = 2.00;
pub const SCALE_QUICK_TICKS: [f32; 8] = [0.50, 0.59, 0.67, 0.77, 1.00, 1.25, 1.50, 2.00];
pub const DRS_FPS_PRESETS: [u32; 5] = [60, 90, 120, 144, 165];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RtxUpscalerMode {
    #[default]
    Fsr1,
    Sgsr1,
    CatmullRom,
}

impl RtxUpscalerMode {
    pub const ALL: [Self; 3] = [Self::Fsr1, Self::Sgsr1, Self::CatmullRom];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fsr1 => "FSR 1 (EASU Edge-Adaptive)",
            Self::Sgsr1 => "SGSR 1 (Fast Single-Pass)",
            Self::CatmullRom => "Catmull-Rom (Anti-Ringing Cubic)",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Fsr1 => "FSR",
            Self::Sgsr1 => "SGSR",
            Self::CatmullRom => "CATM",
        }
    }

    pub fn as_toml(self) -> &'static str {
        match self {
            Self::Fsr1 => "fsr1",
            Self::Sgsr1 => "sgsr1",
            Self::CatmullRom => "catmull_rom",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "fsr1" | "fsr" | "easu" => Some(Self::Fsr1),
            "1" | "sgsr1" | "sgsr" | "gsr" | "snapdragon" => Some(Self::Sgsr1),
            "2" | "catmull_rom" | "catmull-rom" | "catmull" | "cubic" => Some(Self::CatmullRom),
            _ => None,
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Fsr1 => 0,
            Self::Sgsr1 => 1,
            Self::CatmullRom => 2,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Sgsr1,
            2 => Self::CatmullRom,
            _ => Self::Fsr1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RtxDownsampleMode {
    #[default]
    Lanczos2,
    Mitchell,
}

impl RtxDownsampleMode {
    pub const ALL: [Self; 2] = [Self::Lanczos2, Self::Mitchell];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lanczos2 => "Lanczos-2 (Crisp Anti-Ringing)",
            Self::Mitchell => "Mitchell-Netravali (Soft Filmic)",
        }
    }

    pub fn as_toml(self) -> &'static str {
        match self {
            Self::Lanczos2 => "lanczos2",
            Self::Mitchell => "mitchell",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "lanczos2" | "lanczos" => Some(Self::Lanczos2),
            "1" | "mitchell" | "mitchell_netravali" | "mitchell-netravali" | "soft" => {
                Some(Self::Mitchell)
            }
            _ => None,
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Lanczos2 => 0,
            Self::Mitchell => 1,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Mitchell,
            _ => Self::Lanczos2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RtxReflexMode {
    Off,
    On,
    #[default]
    Boost,
}

impl RtxReflexMode {
    pub const ALL: [Self; 3] = [Self::Off, Self::On, Self::Boost];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::On => "On",
            Self::Boost => "On + Boost",
        }
    }

    pub fn as_toml(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
            Self::Boost => "boost",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "disabled" => Some(Self::Off),
            "1" | "on" | "true" | "enabled" => Some(Self::On),
            "2" | "boost" | "ultra" => Some(Self::Boost),
            _ => None,
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::On => 1,
            Self::Boost => 2,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            0 => Self::Off,
            1 => Self::On,
            _ => Self::Boost,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RtxPresentMode {
    #[default]
    Auto,
    Mailbox,
    Immediate,
    Fifo,
}

impl RtxPresentMode {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Mailbox, Self::Immediate, Self::Fifo];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (Mailbox)",
            Self::Mailbox => "Mailbox (Tear-Free)",
            Self::Immediate => "Immediate (Lowest Latency)",
            Self::Fifo => "FIFO (V-Sync)",
        }
    }

    pub fn as_toml(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Mailbox => "mailbox",
            Self::Immediate => "immediate",
            Self::Fifo => "fifo",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "auto" | "default" => Some(Self::Auto),
            "mailbox" => Some(Self::Mailbox),
            "immediate" => Some(Self::Immediate),
            "fifo" | "fifo_relaxed" => Some(Self::Fifo),
            _ => None,
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Auto => 0,
            Self::Mailbox => 1,
            Self::Immediate => 2,
            Self::Fifo => 3,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Self::Mailbox,
            2 => Self::Immediate,
            3 => Self::Fifo,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RtxToneMapMode {
    Off,
    #[default]
    AgX,
    AgxPunchy,
}

impl RtxToneMapMode {
    pub const ALL: [Self; 3] = [Self::Off, Self::AgX, Self::AgxPunchy];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::AgX => "AgX",
            Self::AgxPunchy => "AgX Punchy",
        }
    }

    pub fn as_toml(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::AgX => "agx",
            Self::AgxPunchy => "agx_punchy",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "none" | "disabled" => Some(Self::Off),
            "1" | "agx" | "on" | "true" | "default" => Some(Self::AgX),
            "2" | "punchy" | "agx_punchy" | "agx-punchy" | "agx punchy" => Some(Self::AgxPunchy),
            _ => None,
        }
    }

    pub fn index(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::AgX => 1,
            Self::AgxPunchy => 2,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            0 => Self::Off,
            2 => Self::AgxPunchy,
            _ => Self::AgX,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HardwareProfile {
    CinemaSsaa,
    UltraQuality,
    BalancedVisuals,
    CompetitiveLowLatency,
    FsrQuality,
    SgsrPerformance,
    Handheld60,
    UltraPerformance,
}

impl HardwareProfile {
    pub const ALL: [Self; 8] = [
        Self::CinemaSsaa,
        Self::UltraQuality,
        Self::BalancedVisuals,
        Self::CompetitiveLowLatency,
        Self::FsrQuality,
        Self::SgsrPerformance,
        Self::Handheld60,
        Self::UltraPerformance,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::CinemaSsaa => "cinema_ssaa",
            Self::UltraQuality => "ultra_quality",
            Self::BalancedVisuals => "balanced_visuals",
            Self::CompetitiveLowLatency => "competitive_low_latency",
            Self::FsrQuality => "fsr_quality",
            Self::SgsrPerformance => "sgsr_performance",
            Self::Handheld60 => "handheld_60hz",
            Self::UltraPerformance => "ultra_performance",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cinema_ssaa" | "cinema-ssaa" | "cinema" => Some(Self::CinemaSsaa),
            "ultra_quality" | "ultra-quality" | "rtx_ultra" | "rtx-ultra" | "ultra" => {
                Some(Self::UltraQuality)
            }
            "balanced_visuals" | "balanced-visuals" | "balanced" => Some(Self::BalancedVisuals),
            "competitive_low_latency"
            | "competitive-low-latency"
            | "competitive"
            | "competitive_165" => Some(Self::CompetitiveLowLatency),
            "fsr_quality" | "fsr-quality" | "fsr" => Some(Self::FsrQuality),
            "sgsr_performance" | "sgsr-performance" | "sgsr" | "laptop_igpu" => {
                Some(Self::SgsrPerformance)
            }
            "handheld_60hz" | "handheld-60hz" | "handheld" | "handheld60" => Some(Self::Handheld60),
            "ultra_performance" | "ultra-performance" | "ultra_perf" => {
                Some(Self::UltraPerformance)
            }
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::CinemaSsaa => "Cinema SSAA (2.00x)",
            Self::UltraQuality => "Ultra Quality (1.50x)",
            Self::BalancedVisuals => "Balanced Visuals",
            Self::CompetitiveLowLatency => "Competitive Low-Latency",
            Self::FsrQuality => "FSR Quality",
            Self::SgsrPerformance => "SGSR Performance",
            Self::Handheld60 => "Handheld 60Hz",
            Self::UltraPerformance => "Ultra Performance",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::CinemaSsaa => "Cinema 2.0x",
            Self::UltraQuality => "Ultra 1.5x",
            Self::BalancedVisuals => "Balanced",
            Self::CompetitiveLowLatency => "Competitive",
            Self::FsrQuality => "FSR Quality",
            Self::SgsrPerformance => "SGSR Perf",
            Self::Handheld60 => "Handheld 60",
            Self::UltraPerformance => "Ultra Perf",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::CinemaSsaa => {
                "2.00x Lanczos-2 SSAA, 16x AF, negative LOD bias, VBAO, AgX Punchy, light RCAS"
            }
            Self::UltraQuality => {
                "1.50x Lanczos-2 SSAA, 16x AF, negative LOD bias, VBAO, AgX Punchy, balanced RCAS"
            }
            Self::BalancedVisuals => {
                "1.00x native, text-safe spatial AA, 16x AF, VBAO, AgX, moderate RCAS"
            }
            Self::CompetitiveLowLatency => {
                "1.00x native, VBAO off, AgX off, 16x AF, Immediate sync, Reflex Boost"
            }
            Self::FsrQuality => "0.67x FSR 1 (EASU) + RCAS, 8x AF, VBAO off, AgX",
            Self::SgsrPerformance => {
                "0.59x SGSR 1 + RCAS, 4x AF, VBAO off, built for integrated GPUs and handhelds"
            }
            Self::Handheld60 => {
                "0.67x SGSR 1 + RCAS, 60 FPS cap, FIFO, 4x AF, VBAO off for quiet thermals"
            }
            Self::UltraPerformance => {
                "0.50x SGSR 1 + stronger RCAS, 4x AF, VBAO off, AgX off for max frame rate"
            }
        }
    }

    pub fn prefers_max_roblox_graphics(self) -> bool {
        matches!(
            self,
            Self::CinemaSsaa | Self::UltraQuality | Self::BalancedVisuals
        )
    }

    pub fn config(self) -> RtxUltraConfig {
        let base = RtxUltraConfig::default();
        match self {
            Self::CinemaSsaa => RtxUltraConfig {
                render_scale: 2.00,
                upscaler_mode: RtxUpscalerMode::Fsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.25,
                post_aa: false,
                gtao_enabled: true,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::AgxPunchy,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 16,
                lod_bias: -0.75,
                reflex_mode: RtxReflexMode::Boost,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
            Self::UltraQuality => RtxUltraConfig {
                render_scale: 1.50,
                upscaler_mode: RtxUpscalerMode::Fsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.35,
                post_aa: false,
                gtao_enabled: true,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::AgxPunchy,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 16,
                lod_bias: -0.75,
                reflex_mode: RtxReflexMode::Boost,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
            Self::BalancedVisuals => RtxUltraConfig {
                render_scale: 1.00,
                upscaler_mode: RtxUpscalerMode::Fsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.35,
                post_aa: true,
                gtao_enabled: true,
                gtao_intensity: 0.95,
                gtao_radius: 1.70,
                tonemap_mode: RtxToneMapMode::AgX,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 16,
                lod_bias: -0.50,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
            Self::CompetitiveLowLatency => RtxUltraConfig {
                render_scale: 1.00,
                upscaler_mode: RtxUpscalerMode::Fsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.20,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::Off,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 16,
                lod_bias: -0.50,
                reflex_mode: RtxReflexMode::Boost,
                fps_limit: 0,
                present_mode: RtxPresentMode::Immediate,
                ..base
            },
            Self::FsrQuality => RtxUltraConfig {
                render_scale: 0.67,
                upscaler_mode: RtxUpscalerMode::Fsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.40,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::AgX,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 8,
                lod_bias: -0.50,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
            Self::SgsrPerformance => RtxUltraConfig {
                render_scale: 0.59,
                upscaler_mode: RtxUpscalerMode::Sgsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.45,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::Off,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 4,
                lod_bias: -0.50,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
            Self::Handheld60 => RtxUltraConfig {
                render_scale: 0.67,
                upscaler_mode: RtxUpscalerMode::Sgsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.35,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::Off,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 4,
                lod_bias: -0.35,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 60,
                present_mode: RtxPresentMode::Fifo,
                ..base
            },
            Self::UltraPerformance => RtxUltraConfig {
                render_scale: 0.50,
                upscaler_mode: RtxUpscalerMode::Sgsr1,
                downsample_mode: RtxDownsampleMode::Lanczos2,
                auto_scale: false,
                rcas_strength: 0.55,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::Off,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 4,
                lod_bias: -0.50,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 0,
                present_mode: RtxPresentMode::Auto,
                ..base
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RtxUltraConfig {
    pub render_scale: f32,
    pub upscaler_mode: RtxUpscalerMode,
    pub downsample_mode: RtxDownsampleMode,
    pub auto_scale: bool,
    pub drs_target_fps: u32,
    pub rcas_strength: f32,
    pub post_aa: bool,
    pub gtao_enabled: bool,
    pub gtao_intensity: f32,
    pub gtao_radius: f32,
    pub tonemap_mode: RtxToneMapMode,
    pub exposure: f32,
    pub contrast: f32,
    pub vibrance: f32,
    pub deband_grain: f32,
    pub anisotropy: u32,
    pub lod_bias: f32,
    pub reflex_mode: RtxReflexMode,
    pub fps_limit: u32,
    pub present_mode: RtxPresentMode,
    pub split_compare: bool,
    pub split_position: f32,
    pub window_corners: bool,
}

impl Default for RtxUltraConfig {
    fn default() -> Self {
        Self {
            render_scale: 1.00,
            upscaler_mode: RtxUpscalerMode::Fsr1,
            downsample_mode: RtxDownsampleMode::Lanczos2,
            auto_scale: false,
            drs_target_fps: 120,
            rcas_strength: 0.35,
            post_aa: false,
            gtao_enabled: true,
            gtao_intensity: 1.00,
            gtao_radius: 1.80,
            tonemap_mode: RtxToneMapMode::AgX,
            exposure: 0.00,
            contrast: 1.00,
            vibrance: 0.00,
            deband_grain: 0.00,
            anisotropy: 16,
            lod_bias: -0.75,
            reflex_mode: RtxReflexMode::Boost,
            fps_limit: 0,
            present_mode: RtxPresentMode::Auto,
            split_compare: false,
            split_position: 0.50,
            window_corners: false,
        }
    }
}

impl RtxUltraConfig {
    pub fn mode_badge(&self) -> String {
        let scale = snap_render_scale(self.render_scale);
        if self.auto_scale {
            format!("DRS {} FPS", self.drs_target_fps)
        } else if scale < 0.995 {
            format!("{} {scale:.2}x", self.upscaler_mode.short_badge())
        } else if scale > 1.005 {
            format!("SSAA {scale:.2}x")
        } else {
            "NATIVE 1.00x".to_owned()
        }
    }
}

pub fn snap_render_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        (scale.clamp(MIN_RENDER_SCALE, MAX_RENDER_SCALE) * 100.0).round() / 100.0
    } else {
        1.00
    }
}

pub fn config_path() -> PathBuf {
    glib::user_config_dir().join("onca").join("rtx_ultra.toml")
}

pub fn load() -> RtxUltraConfig {
    let mut cfg = RtxUltraConfig::default();
    if let Ok(text) = fs::read_to_string(config_path()) {
        apply_toml(&mut cfg, &text);
    }
    cfg
}

pub fn save(cfg: &RtxUltraConfig) -> anyhow::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, format_toml(cfg))?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn format_toml(cfg: &RtxUltraConfig) -> String {
    format!(
        "render_scale = {:.2}\n\
         upscaler_mode = \"{}\"\n\
         downsample_mode = \"{}\"\n\
         auto_scale = {}\n\
         drs_target_fps = {}\n\
         rcas_strength = {:.2}\n\
         post_aa = {}\n\
         gtao_enabled = {}\n\
         gtao_intensity = {:.2}\n\
         gtao_radius = {:.2}\n\
         tonemap_mode = \"{}\"\n\
         exposure = {:.2}\n\
         contrast = {:.2}\n\
         vibrance = {:.2}\n\
         deband_grain = {:.2}\n\
         anisotropy = {}\n\
         lod_bias = {:.2}\n\
         reflex_mode = \"{}\"\n\
         fps_limit = {}\n\
         present_mode = \"{}\"\n\
         split_compare = {}\n\
         split_position = {:.3}\n\
         window_corners = {}\n",
        snap_render_scale(cfg.render_scale),
        cfg.upscaler_mode.as_toml(),
        cfg.downsample_mode.as_toml(),
        cfg.auto_scale,
        cfg.drs_target_fps.clamp(30, 360),
        cfg.rcas_strength.clamp(0.0, 1.0),
        cfg.post_aa,
        cfg.gtao_enabled,
        cfg.gtao_intensity.clamp(0.0, 2.0),
        cfg.gtao_radius.clamp(0.5, 4.0),
        cfg.tonemap_mode.as_toml(),
        cfg.exposure.clamp(-1.0, 1.0),
        cfg.contrast.clamp(0.8, 1.4),
        cfg.vibrance.clamp(-0.5, 1.0),
        cfg.deband_grain.clamp(0.0, 1.0),
        cfg.anisotropy.min(16),
        cfg.lod_bias.clamp(-4.0, 4.0),
        cfg.reflex_mode.as_toml(),
        cfg.fps_limit.min(1000),
        cfg.present_mode.as_toml(),
        cfg.split_compare,
        cfg.split_position.clamp(0.02, 0.98),
        cfg.window_corners,
    )
}

pub fn apply_toml(cfg: &mut RtxUltraConfig, text: &str) {
    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim().trim_matches('"');
        match key {
            "render_scale" | "supersample_scale" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.render_scale = snap_render_scale(v);
                }
            }
            "upscaler_mode" => {
                if let Some(mode) = RtxUpscalerMode::parse(val) {
                    cfg.upscaler_mode = mode;
                }
            }
            "downsample_mode" => {
                if let Some(mode) = RtxDownsampleMode::parse(val) {
                    cfg.downsample_mode = mode;
                }
            }
            "auto_scale" => {
                if let Some(b) = parse_bool(val) {
                    cfg.auto_scale = b;
                }
            }
            "drs_target_fps" => {
                if let Ok(v) = val.parse::<u32>() {
                    cfg.drs_target_fps = v.clamp(30, 360);
                }
            }
            "rcas_strength" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.rcas_strength = v.clamp(0.0, 1.0);
                }
            }
            "post_aa" => {
                if let Some(b) = parse_bool(val) {
                    cfg.post_aa = b;
                }
            }
            "gtao_enabled" => {
                if let Some(b) = parse_bool(val) {
                    cfg.gtao_enabled = b;
                }
            }
            "gtao_intensity" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.gtao_intensity = v.clamp(0.0, 2.0);
                }
            }
            "gtao_radius" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.gtao_radius = v.clamp(0.5, 4.0);
                }
            }
            "tonemap_mode" => {
                if let Some(mode) = RtxToneMapMode::parse(val) {
                    cfg.tonemap_mode = mode;
                }
            }
            "exposure" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.exposure = v.clamp(-1.0, 1.0);
                }
            }
            "contrast" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.contrast = v.clamp(0.8, 1.4);
                }
            }
            "vibrance" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.vibrance = v.clamp(-0.5, 1.0);
                }
            }
            "deband_grain" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.deband_grain = v.clamp(0.0, 1.0);
                }
            }
            "anisotropy" => {
                if let Ok(v) = val.parse::<u32>() {
                    cfg.anisotropy = v.min(16);
                }
            }
            "lod_bias" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.lod_bias = v.clamp(-4.0, 4.0);
                }
            }
            "reflex_mode" => {
                if let Some(mode) = RtxReflexMode::parse(val) {
                    cfg.reflex_mode = mode;
                }
            }
            "fps_limit" => {
                if let Ok(v) = val.parse::<u32>() {
                    cfg.fps_limit = v.min(1000);
                }
            }
            "present_mode" => {
                if let Some(mode) = RtxPresentMode::parse(val) {
                    cfg.present_mode = mode;
                }
            }
            "split_compare" => {
                if let Some(b) = parse_bool(val) {
                    cfg.split_compare = b;
                }
            }
            "split_position" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.split_position = v.clamp(0.02, 0.98);
                }
            }
            "window_corners" => {
                if let Some(b) = parse_bool(val) {
                    cfg.window_corners = b;
                }
            }
            _ => {}
        }
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "on" | "yes" | "enabled" => Some(true),
        "0" | "false" | "off" | "no" | "disabled" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_rtx_ultra_toml_schema() {
        let mut original = HardwareProfile::FsrQuality.config();
        original.downsample_mode = RtxDownsampleMode::Mitchell;
        original.auto_scale = true;
        original.drs_target_fps = 144;
        original.vibrance = 0.25;
        original.deband_grain = 0.30;
        original.window_corners = true;
        let text = format_toml(&original);
        let mut parsed = RtxUltraConfig::default();
        apply_toml(&mut parsed, &text);
        assert!((parsed.render_scale - 0.67).abs() < 1e-3);
        assert_eq!(parsed.upscaler_mode, RtxUpscalerMode::Fsr1);
        assert_eq!(parsed.downsample_mode, RtxDownsampleMode::Mitchell);
        assert!(parsed.auto_scale);
        assert_eq!(parsed.drs_target_fps, 144);
        assert!((parsed.vibrance - 0.25).abs() < 1e-3);
        assert!((parsed.deband_grain - 0.30).abs() < 1e-3);
        assert_eq!(parsed.window_corners, original.window_corners);

        let mut legacy = RtxUltraConfig::default();
        apply_toml(&mut legacy, "supersample_scale = 1.50\n");
        assert!((legacy.render_scale - 1.50).abs() < 1e-3);
    }

    #[test]
    fn all_eight_presets_are_valid_and_distinct() {
        for profile in HardwareProfile::ALL {
            assert_eq!(HardwareProfile::parse(profile.id()), Some(profile));
            let cfg = profile.config();
            assert!(cfg.render_scale >= MIN_RENDER_SCALE && cfg.render_scale <= MAX_RENDER_SCALE);
        }
        assert_eq!(
            HardwareProfile::FsrQuality.config().mode_badge(),
            "FSR 0.67x"
        );
        assert_eq!(
            HardwareProfile::SgsrPerformance.config().mode_badge(),
            "SGSR 0.59x"
        );
        assert_eq!(
            HardwareProfile::UltraQuality.config().mode_badge(),
            "SSAA 1.50x"
        );
        assert_eq!(
            HardwareProfile::BalancedVisuals.config().mode_badge(),
            "NATIVE 1.00x"
        );
        assert_eq!(HardwareProfile::Handheld60.config().fps_limit, 60);
        assert_eq!(
            HardwareProfile::CompetitiveLowLatency.config().present_mode,
            RtxPresentMode::Immediate
        );
    }
}
