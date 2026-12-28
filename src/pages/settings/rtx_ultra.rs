use super::bound_rows::switch_row;
use crate::backend::rtx_config::{
    self, HardwareProfile, RtxPresentMode, RtxReflexMode, RtxToneMapMode, RtxUltraConfig,
};
use crate::state::AppState;
use adw::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const AF_VALUES: [u32; 4] = [0, 4, 8, 16];
const AF_LABELS: [&str; 4] = ["Off (1x)", "4x", "8x", "16x"];

pub fn rtx_ultra_section(state: &AppState) -> gtk::Box {
    let config = Rc::new(RefCell::new(rtx_config::load()));
    let syncing = Rc::new(Cell::new(false));

    let persist = {
        let config = Rc::clone(&config);
        let state = state.clone();
        move || {
            let snapshot = *config.borrow();
            if let Err(error) = rtx_config::save(&snapshot) {
                state.report_error(&format!(
                    "Couldn't save ~/.config/onca/rtx_ultra.toml: {error:#}"
                ));
            } else {
                state.set_rtx_config_revision(state.rtx_config_revision().wrapping_add(1));
            }
        }
    };

    let scale_row = adw::SpinRow::builder()
        .title("Supersampling Scale")
        .subtitle("1.00x native up to 2.00x internal render scale with Lanczos-2 downsample")
        .adjustment(&gtk::Adjustment::new(1.0, 1.0, 2.0, 0.05, 0.25, 0.0))
        .digits(2)
        .build();
    let rcas_row = adw::SpinRow::builder()
        .title("RCAS Sharpening")
        .subtitle("Luma-preserving AMD FidelityFX RCAS strength (0.00 - 1.00)")
        .adjustment(&gtk::Adjustment::new(0.35, 0.0, 1.0, 0.05, 0.15, 0.0))
        .digits(2)
        .build();
    let aa_row = adw::SwitchRow::builder()
        .title("Post-AA (FXAA 3.11 @ 1.0x)")
        .subtitle("Lightweight edge anti-aliasing when running at 1.00x native scale")
        .build();

    let af_row = adw::ComboRow::builder()
        .title("Anisotropic Filtering")
        .subtitle("Sharpens road textures, decals, and text at oblique angles")
        .model(&gtk::StringList::new(&AF_LABELS))
        .build();
    let lod_row = adw::SpinRow::builder()
        .title("Mipmap LOD Bias")
        .subtitle("Negative bias pulls sharper mip levels (auto-scales with supersampling)")
        .adjustment(&gtk::Adjustment::new(-0.75, -2.0, 0.0, 0.05, 0.25, 0.0))
        .digits(2)
        .build();

    let gtao_row = adw::SwitchRow::builder()
        .title("3D Ambient Occlusion (VBAO / GTAO)")
        .subtitle("Visibility-bitmask contact shadows + multi-bounce AO (3D scene only)")
        .build();
    let gtao_intensity_row = adw::SpinRow::builder()
        .title("AO Intensity")
        .subtitle("Strength of 3D contact shadows (0.00 - 2.00)")
        .adjustment(&gtk::Adjustment::new(1.0, 0.0, 2.0, 0.05, 0.25, 0.0))
        .digits(2)
        .build();
    let gtao_radius_row = adw::SpinRow::builder()
        .title("AO Radius")
        .subtitle("World-space sampling radius around wheels, curbs, and walls")
        .adjustment(&gtk::Adjustment::new(1.8, 0.5, 4.0, 0.1, 0.5, 0.0))
        .digits(2)
        .build();

    let tm_labels: Vec<&str> = RtxToneMapMode::ALL.iter().map(|m| m.label()).collect();
    let tonemap_row = adw::ComboRow::builder()
        .title("Filmic Tone Mapping")
        .subtitle("AgX chromatic path-to-white prevents blown-out headlights and neon")
        .model(&gtk::StringList::new(&tm_labels))
        .build();
    let exposure_row = adw::SpinRow::builder()
        .title("Exposure Trim (EV)")
        .subtitle("Fine-tunes overall 3D brightness (-1.00 to +1.00 EV)")
        .adjustment(&gtk::Adjustment::new(0.0, -1.0, 1.0, 0.05, 0.2, 0.0))
        .digits(2)
        .build();
    let contrast_row = adw::SpinRow::builder()
        .title("Contrast Punch")
        .subtitle("Adjusts AgX shadow depth and filmic toe (0.80 - 1.40)")
        .adjustment(&gtk::Adjustment::new(1.0, 0.8, 1.4, 0.05, 0.1, 0.0))
        .digits(2)
        .build();

    let reflex_labels: Vec<&str> = RtxReflexMode::ALL.iter().map(|m| m.label()).collect();
    let reflex_row = adw::ComboRow::builder()
        .title("NVIDIA Reflex (VK_NV_low_latency2)")
        .subtitle("Hardware low-latency sleep &amp; boost clocks (NVIDIA VK_NV_low_latency2)")
        .model(&gtk::StringList::new(&reflex_labels))
        .build();
    let present_labels: Vec<&str> = RtxPresentMode::ALL.iter().map(|m| m.label()).collect();
    let present_row = adw::ComboRow::builder()
        .title("Present Mode / V-Sync")
        .subtitle("Synced live with the in-game Insert overlay")
        .model(&gtk::StringList::new(&present_labels))
        .build();
    let fps_row = adw::SpinRow::builder()
        .title("FPS Limit")
        .subtitle("0 uncapped (240 in Roblox XML); synced to FramerateCap on launch")
        .adjustment(&gtk::Adjustment::new(0.0, 0.0, 360.0, 5.0, 30.0, 0.0))
        .digits(0)
        .build();
    let split_row = adw::SwitchRow::builder()
        .title("Split-Screen Before / After")
        .subtitle("Compare raw Roblox (left) against full Onca RTX Ultra (right)")
        .build();
    let split_pos_row = adw::SpinRow::builder()
        .title("Split Divider Position")
        .subtitle("Horizontal divider fraction (0.02 - 0.98)")
        .adjustment(&gtk::Adjustment::new(0.5, 0.02, 0.98, 0.02, 0.1, 0.0))
        .digits(2)
        .build();

    let sync_widgets = {
        let config = Rc::clone(&config);
        let syncing = Rc::clone(&syncing);
        let scale_row = scale_row.clone();
        let rcas_row = rcas_row.clone();
        let aa_row = aa_row.clone();
        let af_row = af_row.clone();
        let lod_row = lod_row.clone();
        let gtao_row = gtao_row.clone();
        let gtao_intensity_row = gtao_intensity_row.clone();
        let gtao_radius_row = gtao_radius_row.clone();
        let tonemap_row = tonemap_row.clone();
        let exposure_row = exposure_row.clone();
        let contrast_row = contrast_row.clone();
        let reflex_row = reflex_row.clone();
        let present_row = present_row.clone();
        let fps_row = fps_row.clone();
        let split_row = split_row.clone();
        let split_pos_row = split_pos_row.clone();
        move || {
            syncing.set(true);
            let c = *config.borrow();
            scale_row.set_value(f64::from(c.supersample_scale));
            rcas_row.set_value(f64::from(c.rcas_strength));
            aa_row.set_active(c.post_aa);
            af_row.set_selected(af_index(c.anisotropy));
            lod_row.set_value(f64::from(c.lod_bias));
            gtao_row.set_active(c.gtao_enabled);
            gtao_intensity_row.set_value(f64::from(c.gtao_intensity));
            gtao_radius_row.set_value(f64::from(c.gtao_radius));
            tonemap_row.set_selected(c.tonemap_mode.index());
            exposure_row.set_value(f64::from(c.exposure));
            contrast_row.set_value(f64::from(c.contrast));
            reflex_row.set_selected(c.reflex_mode.index());
            present_row.set_selected(c.present_mode.index());
            fps_row.set_value(f64::from(c.fps_limit));
            split_row.set_active(c.split_compare);
            split_pos_row.set_value(f64::from(c.split_position));
            syncing.set(false);
        }
    };
    sync_widgets();

    wire_spin(&scale_row, &config, &syncing, &persist, |c, v| {
        c.supersample_scale = ((v as f32).clamp(1.0, 2.0) * 20.0).round() / 20.0;
    });
    wire_spin(&rcas_row, &config, &syncing, &persist, |c, v| {
        c.rcas_strength = (v as f32).clamp(0.0, 1.0);
    });
    wire_switch(&aa_row, &config, &syncing, &persist, |c, v| c.post_aa = v);
    wire_combo(&af_row, &config, &syncing, &persist, |c, idx| {
        c.anisotropy = AF_VALUES.get(idx as usize).copied().unwrap_or(16);
    });
    wire_spin(&lod_row, &config, &syncing, &persist, |c, v| {
        c.lod_bias = (v as f32).clamp(-2.0, 0.0);
    });
    wire_switch(&gtao_row, &config, &syncing, &persist, |c, v| {
        c.gtao_enabled = v;
    });
    wire_spin(&gtao_intensity_row, &config, &syncing, &persist, |c, v| {
        c.gtao_intensity = (v as f32).clamp(0.0, 2.0);
    });
    wire_spin(&gtao_radius_row, &config, &syncing, &persist, |c, v| {
        c.gtao_radius = (v as f32).clamp(0.5, 4.0);
    });
    wire_combo(&tonemap_row, &config, &syncing, &persist, |c, idx| {
        c.tonemap_mode = RtxToneMapMode::from_index(idx);
    });
    wire_spin(&exposure_row, &config, &syncing, &persist, |c, v| {
        c.exposure = (v as f32).clamp(-1.0, 1.0);
    });
    wire_spin(&contrast_row, &config, &syncing, &persist, |c, v| {
        c.contrast = (v as f32).clamp(0.8, 1.4);
    });
    wire_combo(&reflex_row, &config, &syncing, &persist, |c, idx| {
        c.reflex_mode = RtxReflexMode::from_index(idx);
    });
    wire_combo(&present_row, &config, &syncing, &persist, |c, idx| {
        c.present_mode = RtxPresentMode::from_index(idx);
    });
    wire_spin(&fps_row, &config, &syncing, &persist, |c, v| {
        c.fps_limit = v.round().clamp(0.0, 360.0) as u32;
    });
    wire_switch(&split_row, &config, &syncing, &persist, |c, v| {
        c.split_compare = v;
    });
    wire_spin(&split_pos_row, &config, &syncing, &persist, |c, v| {
        c.split_position = (v as f32).clamp(0.02, 0.98);
    });

    let profiles_group = adw::PreferencesGroup::builder()
        .title("Onca RTX Ultra Profiles")
        .description(
            "Synced directly with ~/.config/onca/rtx_ultra.toml and the in-game Insert overlay.",
        )
        .build();
    for profile in HardwareProfile::ALL {
        let apply_btn = gtk::Button::builder()
            .label("Apply")
            .valign(gtk::Align::Center)
            .build();
        apply_btn.connect_clicked({
            let config = Rc::clone(&config);
            let sync_widgets = sync_widgets.clone();
            let persist = persist.clone();
            let state = state.clone();
            move |_| {
                *config.borrow_mut() = profile.config();
                state.set_force_max_roblox_graphics(profile == HardwareProfile::RtxUltra);
                sync_widgets();
                persist();
            }
        });
        let row = adw::ActionRow::builder()
            .title(profile.title())
            .subtitle(profile.subtitle())
            .build();
        row.add_suffix(&apply_btn);
        profiles_group.add(&row);
    }

    let reset_row = adw::ButtonRow::builder()
        .title("Reset RTX Ultra Defaults")
        .build();
    reset_row.connect_activated({
        let config = Rc::clone(&config);
        let sync_widgets = sync_widgets.clone();
        let persist = persist.clone();
        let state = state.clone();
        move |_| {
            *config.borrow_mut() = RtxUltraConfig::default();
            state.set_force_max_roblox_graphics(true);
            sync_widgets();
            persist();
        }
    });
    profiles_group.add(&reset_row);

    let max_graphics_row = switch_row(
        state,
        "force-max-roblox-graphics",
        "Force Roblox Manual Max Graphics (10/10)",
    );
    max_graphics_row
        .set_subtitle("Switches Roblox from Automatic to Manual max quality (10/10) before launch");

    let scene_group = adw::PreferencesGroup::builder()
        .title("3D Scene Pipeline (Pre-HUD)")
        .build();
    scene_group.add(&max_graphics_row);
    scene_group.add(&gtao_row);
    scene_group.add(&gtao_intensity_row);
    scene_group.add(&gtao_radius_row);
    scene_group.add(&tonemap_row);
    scene_group.add(&exposure_row);
    scene_group.add(&contrast_row);

    let output_group = adw::PreferencesGroup::builder()
        .title("Supersampling, Sharpening &amp; Textures")
        .build();
    output_group.add(&scale_row);
    output_group.add(&rcas_row);
    output_group.add(&aa_row);
    output_group.add(&af_row);
    output_group.add(&lod_row);

    let sync_group = adw::PreferencesGroup::builder()
        .title("Latency, Sync &amp; Diagnostics")
        .build();
    sync_group.add(&reflex_row);
    sync_group.add(&present_row);
    sync_group.add(&fps_row);
    sync_group.add(&split_row);
    sync_group.add(&split_pos_row);

    let trace_row = switch_row(state, "onca-trace-passes", "Trace 3D render passes");
    trace_row.set_subtitle("Sets ONCA_TRACE_PASSES=1 to log pass signatures in game logs");
    sync_group.add(&trace_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 14);
    section.append(&profiles_group);
    section.append(&scene_group);
    section.append(&output_group);
    section.append(&sync_group);

    let reload_from_disk = {
        let config = Rc::clone(&config);
        let sync_widgets = sync_widgets.clone();
        move || {
            *config.borrow_mut() = rtx_config::load();
            sync_widgets();
        }
    };
    let reload_on_map = reload_from_disk.clone();
    section.connect_map(move |_| reload_on_map());
    state.connect_notify_local(Some("rtx-config-revision"), move |_, _| reload_from_disk());

    section
}

fn af_index(anisotropy: u32) -> u32 {
    match anisotropy {
        0..=1 => 0,
        2..=4 => 1,
        5..=8 => 2,
        _ => 3,
    }
}

fn wire_spin(
    row: &adw::SpinRow,
    config: &Rc<RefCell<RtxUltraConfig>>,
    syncing: &Rc<Cell<bool>>,
    persist: &(impl Fn() + Clone + 'static),
    apply: impl Fn(&mut RtxUltraConfig, f64) + 'static,
) {
    let config = Rc::clone(config);
    let syncing = Rc::clone(syncing);
    let persist = persist.clone();
    row.connect_value_notify(move |row| {
        if syncing.get() {
            return;
        }
        apply(&mut config.borrow_mut(), row.value());
        persist();
    });
}

fn wire_switch(
    row: &adw::SwitchRow,
    config: &Rc<RefCell<RtxUltraConfig>>,
    syncing: &Rc<Cell<bool>>,
    persist: &(impl Fn() + Clone + 'static),
    apply: impl Fn(&mut RtxUltraConfig, bool) + 'static,
) {
    let config = Rc::clone(config);
    let syncing = Rc::clone(syncing);
    let persist = persist.clone();
    row.connect_active_notify(move |row| {
        if syncing.get() {
            return;
        }
        apply(&mut config.borrow_mut(), row.is_active());
        persist();
    });
}

fn wire_combo(
    row: &adw::ComboRow,
    config: &Rc<RefCell<RtxUltraConfig>>,
    syncing: &Rc<Cell<bool>>,
    persist: &(impl Fn() + Clone + 'static),
    apply: impl Fn(&mut RtxUltraConfig, u32) + 'static,
) {
    let config = Rc::clone(config);
    let syncing = Rc::clone(syncing);
    let persist = persist.clone();
    row.connect_selected_notify(move |row| {
        if syncing.get() {
            return;
        }
        apply(&mut config.borrow_mut(), row.selected());
        persist();
    });
}
