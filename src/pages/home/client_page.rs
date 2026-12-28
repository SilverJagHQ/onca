use super::logs_button::logs_button;
use super::play_button::play_button;
use super::playtime_label::playtime_label;
use super::recent_servers::{recent_servers_card, rejoin_last_button};
use super::status_label::status_label;
use crate::backend::rtx_config::{self, HardwareProfile, RtxReflexMode, RtxToneMapMode};
use crate::components::icon::app_icon;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

pub fn client_page(state: &AppState, client: Client) -> gtk::Widget {
    let logo = app_icon(128);
    logo.add_css_class("onca-hero-logo");

    let title = gtk::Label::builder()
        .label(client.home_title().to_ascii_uppercase())
        .css_classes(["onca-hero-title"])
        .build();

    let badges = rtx_badge_strip(state);
    let preset_picker = quick_preset_picker(state);
    let subtitle = status_label(state, client);
    let logs_button = logs_button(state, client);
    let play_button = play_button(state, client);

    let actions = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk::Align::Center)
        .margin_top(4)
        .build();
    actions.append(&play_button);
    if client == Client::Player {
        actions.append(&rejoin_last_button(state));
    }

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .margin_top(18)
        .margin_bottom(24)
        .margin_start(16)
        .margin_end(16)
        .vexpand(true)
        .build();
    content.append(&logo);
    content.append(&title);
    if client == Client::Player {
        content.append(&badges);
        content.append(&preset_picker);
    }
    content.append(&subtitle);
    if client == Client::Player {
        content.append(&playtime_label(state));
    }
    content.append(&logs_button);
    content.append(&actions);
    if client == Client::Player {
        content.append(&recent_servers_card(state));
    }

    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&content)
        .build()
        .upcast()
}

fn quick_preset_picker(state: &AppState) -> gtk::Box {
    let mut items = vec!["Quick Preset: Custom"];
    for profile in HardwareProfile::ALL {
        items.push(profile.title());
    }
    let model = gtk::StringList::new(&items);
    let dropdown = gtk::DropDown::builder()
        .model(&model)
        .halign(gtk::Align::Center)
        .tooltip_text("Apply an Onca graphics preset immediately")
        .build();

    let syncing = Rc::new(Cell::new(false));
    let sync_selection = {
        let syncing = Rc::clone(&syncing);
        move |dropdown: &gtk::DropDown| {
            syncing.set(true);
            let current = rtx_config::load();
            let matched = HardwareProfile::ALL
                .iter()
                .position(|profile| matches_preset(&current, &profile.config()))
                .map_or(0, |idx| (idx + 1) as u32);
            dropdown.set_selected(matched);
            syncing.set(false);
        }
    };
    sync_selection(&dropdown);

    dropdown.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        #[strong]
        syncing,
        move |dropdown| {
            if syncing.get() {
                return;
            }
            let sel = dropdown.selected();
            if sel == 0 {
                return;
            }
            if let Some(profile) = HardwareProfile::ALL.get((sel - 1) as usize).copied() {
                let cfg = profile.config();
                state.set_force_max_roblox_graphics(profile.prefers_max_roblox_graphics());
                if let Err(error) = rtx_config::save(&cfg) {
                    state.report_error(&format!(
                        "Couldn't save ~/.config/onca/rtx_ultra.toml: {error:#}"
                    ));
                } else {
                    state.set_rtx_config_revision(state.rtx_config_revision().wrapping_add(1));
                }
            }
        }
    ));

    let sync_on_notify = sync_selection.clone();
    state.connect_notify_local(
        Some("rtx-config-revision"),
        glib::clone!(
            #[weak]
            dropdown,
            move |_, _| sync_on_notify(&dropdown)
        ),
    );
    dropdown.connect_map(move |dropdown| sync_selection(dropdown));

    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .halign(gtk::Align::Center)
        .margin_top(2)
        .build();
    row.append(&dropdown);
    row
}

fn matches_preset(a: &rtx_config::RtxUltraConfig, b: &rtx_config::RtxUltraConfig) -> bool {
    (a.render_scale - b.render_scale).abs() < 0.015
        && a.upscaler_mode == b.upscaler_mode
        && a.downsample_mode == b.downsample_mode
        && a.auto_scale == b.auto_scale
        && a.gtao_enabled == b.gtao_enabled
        && a.tonemap_mode == b.tonemap_mode
        && a.anisotropy == b.anisotropy
        && a.reflex_mode == b.reflex_mode
        && a.fps_limit == b.fps_limit
        && a.present_mode == b.present_mode
}

fn rtx_badge_strip(state: &AppState) -> gtk::Box {
    let strip = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .halign(gtk::Align::Center)
        .build();

    let refresh = move |strip: &gtk::Box| {
        while let Some(child) = strip.first_child() {
            strip.remove(&child);
        }
        let cfg = rtx_config::load();
        let mode_text = cfg.mode_badge();
        let mode_accent = cfg.auto_scale || (cfg.render_scale - 1.0).abs() > 0.01;
        let mut pills: Vec<(String, bool)> = vec![(mode_text, mode_accent)];
        if cfg.gtao_enabled {
            pills.push(("VBAO".to_owned(), true));
        }
        match cfg.tonemap_mode {
            RtxToneMapMode::Off => {}
            RtxToneMapMode::AgX => pills.push(("AgX".to_owned(), true)),
            RtxToneMapMode::AgxPunchy => pills.push(("AgX PUNCHY".to_owned(), true)),
        }
        if cfg.anisotropy >= 2 {
            pills.push((format!("{}x AF", cfg.anisotropy), false));
        }
        if cfg.reflex_mode != RtxReflexMode::Off {
            pills.push(("REFLEX".to_owned(), true));
        }
        if cfg.fps_limit > 0 {
            pills.push((format!("{} FPS", cfg.fps_limit), false));
        }
        for (text, accent) in pills {
            let label = gtk::Label::builder()
                .label(text)
                .css_classes(if accent {
                    vec!["onca-badge", "onca-badge-accent"]
                } else {
                    vec!["onca-badge"]
                })
                .build();
            strip.append(&label);
        }
    };

    refresh(&strip);
    state.connect_notify_local(
        Some("rtx-config-revision"),
        glib::clone!(
            #[weak]
            strip,
            move |_, _| refresh(&strip)
        ),
    );
    strip.connect_map(move |strip| refresh(strip));
    strip
}
