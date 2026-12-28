use super::logs_button::logs_button;
use super::play_button::play_button;
use super::playtime_label::playtime_label;
use super::recent_servers::{recent_servers_card, rejoin_last_button};
use super::status_label::status_label;
use crate::backend::rtx_config::{self, RtxReflexMode, RtxToneMapMode};
use crate::components::icon::app_icon;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;

pub fn client_page(state: &AppState, client: Client) -> gtk::Widget {
    let logo = app_icon(128);
    logo.add_css_class("onca-hero-logo");

    let title = gtk::Label::builder()
        .label(client.home_title().to_ascii_uppercase())
        .css_classes(["onca-hero-title"])
        .build();

    let badges = rtx_badge_strip(state);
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
        let mut pills: Vec<(String, bool)> = vec![(
            format!("{:.2}x", cfg.supersample_scale),
            cfg.supersample_scale > 1.01,
        )];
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
