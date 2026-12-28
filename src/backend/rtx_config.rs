use gtk::glib;
use std::fs;
use std::path::PathBuf;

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
    RtxUltra,
    Competitive165,
    LaptopIgpu,
}

impl HardwareProfile {
    pub const ALL: [Self; 3] = [Self::RtxUltra, Self::Competitive165, Self::LaptopIgpu];

    pub fn title(self) -> &'static str {
        match self {
            Self::RtxUltra => "RTX Ultra",
            Self::Competitive165 => "Competitive 165Hz",
            Self::LaptopIgpu => "Laptop / iGPU",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::RtxUltra => "1.50x Lanczos-2, RCAS, VBAO, AgX Punchy, 16x AF, Reflex Boost",
            Self::Competitive165 => {
                "1.00x native, RCAS 40%, AgX, Immediate sync, 165 FPS, Reflex Boost"
            }
            Self::LaptopIgpu => "1.00x native, FXAA 3.11, 8x AF, Mailbox, 60 FPS cap",
        }
    }

    pub fn config(self) -> RtxUltraConfig {
        match self {
            Self::RtxUltra => RtxUltraConfig {
                supersample_scale: 1.50,
                rcas_strength: 0.35,
                post_aa: false,
                gtao_enabled: true,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::AgxPunchy,
                exposure: 0.00,
                contrast: 1.05,
                anisotropy: 16,
                lod_bias: -0.75,
                reflex_mode: RtxReflexMode::Boost,
                fps_limit: 165,
                present_mode: RtxPresentMode::Mailbox,
                split_compare: false,
                split_position: 0.50,
                window_corners: false,
            },
            Self::Competitive165 => RtxUltraConfig {
                supersample_scale: 1.00,
                rcas_strength: 0.40,
                post_aa: false,
                gtao_enabled: false,
                gtao_intensity: 1.00,
                gtao_radius: 1.80,
                tonemap_mode: RtxToneMapMode::AgX,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 16,
                lod_bias: -0.75,
                reflex_mode: RtxReflexMode::Boost,
                fps_limit: 165,
                present_mode: RtxPresentMode::Immediate,
                split_compare: false,
                split_position: 0.50,
                window_corners: false,
            },
            Self::LaptopIgpu => RtxUltraConfig {
                supersample_scale: 1.00,
                rcas_strength: 0.25,
                post_aa: true,
                gtao_enabled: false,
                gtao_intensity: 0.80,
                gtao_radius: 1.50,
                tonemap_mode: RtxToneMapMode::Off,
                exposure: 0.00,
                contrast: 1.00,
                anisotropy: 8,
                lod_bias: -0.35,
                reflex_mode: RtxReflexMode::On,
                fps_limit: 60,
                present_mode: RtxPresentMode::Mailbox,
                split_compare: false,
                split_position: 0.50,
                window_corners: false,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RtxUltraConfig {
    pub supersample_scale: f32,
    pub rcas_strength: f32,
    pub post_aa: bool,
    pub gtao_enabled: bool,
    pub gtao_intensity: f32,
    pub gtao_radius: f32,
    pub tonemap_mode: RtxToneMapMode,
    pub exposure: f32,
    pub contrast: f32,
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
            supersample_scale: 1.00,
            rcas_strength: 0.35,
            post_aa: false,
            gtao_enabled: true,
            gtao_intensity: 1.00,
            gtao_radius: 1.80,
            tonemap_mode: RtxToneMapMode::AgX,
            exposure: 0.00,
            contrast: 1.00,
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
        "supersample_scale = {:.2}\n\
         rcas_strength = {:.2}\n\
         post_aa = {}\n\
         gtao_enabled = {}\n\
         gtao_intensity = {:.2}\n\
         gtao_radius = {:.2}\n\
         tonemap_mode = \"{}\"\n\
         exposure = {:.2}\n\
         contrast = {:.2}\n\
         anisotropy = {}\n\
         lod_bias = {:.2}\n\
         reflex_mode = \"{}\"\n\
         fps_limit = {}\n\
         present_mode = \"{}\"\n\
         split_compare = {}\n\
         split_position = {:.3}\n\
         window_corners = {}\n",
        cfg.supersample_scale.clamp(1.0, 2.0),
        cfg.rcas_strength.clamp(0.0, 1.0),
        cfg.post_aa,
        cfg.gtao_enabled,
        cfg.gtao_intensity.clamp(0.0, 2.0),
        cfg.gtao_radius.clamp(0.5, 4.0),
        cfg.tonemap_mode.as_toml(),
        cfg.exposure.clamp(-1.0, 1.0),
        cfg.contrast.clamp(0.8, 1.4),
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
            "supersample_scale" => {
                if let Ok(v) = val.parse::<f32>()
                    && v.is_finite()
                {
                    cfg.supersample_scale = (v.clamp(1.0, 2.0) * 20.0).round() / 20.0;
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
        let mut original = HardwareProfile::RtxUltra.config();
        assert!(!original.window_corners);
        original.window_corners = true;
        let text = format_toml(&original);
        let mut parsed = RtxUltraConfig::default();
        apply_toml(&mut parsed, &text);
        assert!((parsed.supersample_scale - original.supersample_scale).abs() < 1e-3);
        assert!((parsed.rcas_strength - original.rcas_strength).abs() < 1e-3);
        assert_eq!(parsed.post_aa, original.post_aa);
        assert_eq!(parsed.gtao_enabled, original.gtao_enabled);
        assert!((parsed.gtao_intensity - original.gtao_intensity).abs() < 1e-3);
        assert!((parsed.gtao_radius - original.gtao_radius).abs() < 1e-3);
        assert_eq!(parsed.tonemap_mode, original.tonemap_mode);
        assert!((parsed.exposure - original.exposure).abs() < 1e-3);
        assert!((parsed.contrast - original.contrast).abs() < 1e-3);
        assert_eq!(parsed.anisotropy, original.anisotropy);
        assert!((parsed.lod_bias - original.lod_bias).abs() < 1e-3);
        assert_eq!(parsed.reflex_mode, original.reflex_mode);
        assert_eq!(parsed.fps_limit, original.fps_limit);
        assert_eq!(parsed.present_mode, original.present_mode);
        assert_eq!(parsed.split_compare, original.split_compare);
        assert!((parsed.split_position - original.split_position).abs() < 1e-3);
        assert_eq!(parsed.window_corners, original.window_corners);
    }

    #[test]
    fn hardware_profiles_have_distinct_targets() {
        let ultra = HardwareProfile::RtxUltra.config();
        let comp = HardwareProfile::Competitive165.config();
        let igpu = HardwareProfile::LaptopIgpu.config();
        assert!(ultra.supersample_scale > comp.supersample_scale);
        assert!(ultra.gtao_enabled && !comp.gtao_enabled);
        assert_eq!(comp.present_mode, RtxPresentMode::Immediate);
        assert_eq!(igpu.fps_limit, 60);
    }
}
