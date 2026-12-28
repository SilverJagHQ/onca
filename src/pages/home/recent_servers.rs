use crate::backend;
use crate::backend::game_profiles;
use crate::backend::rtx_config::HardwareProfile;
use crate::state::{AppState, Client, PlayedGame};
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_REJOIN: [&str; 6] = [
    "server-history",
    "can-play",
    "busy",
    "player-session",
    "roblox-installed",
    "rosemary-installed",
];

pub fn rejoin_last_button(state: &AppState) -> gtk::Button {
    let content = adw::ButtonContent::builder()
        .label("Rejoin Last Server")
        .icon_name("view-refresh-symbolic")
        .build();
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["onca-rejoin-btn"])
        .halign(gtk::Align::Center)
        .build();

    let latest = Rc::new(RefCell::new(None::<(u64, String)>));

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[strong]
        latest,
        move |_| {
            if let Some((place_id, job_id)) = latest.borrow().clone() {
                backend::rejoin_server(&state, place_id, &job_id);
            }
        }
    ));

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_REJOIN,
        glib::clone!(
            #[weak]
            button,
            #[weak]
            content,
            #[strong]
            latest,
            move |state| update_rejoin_button(&button, &content, &latest, state)
        ),
    );

    button
}

fn update_rejoin_button(
    button: &gtk::Button,
    content: &adw::ButtonContent,
    latest: &Rc<RefCell<Option<(u64, String)>>>,
    state: &AppState,
) {
    let history = state.server_history();
    let recent = history
        .0
        .first()
        .and_then(|game| game.servers.first().map(|server| (game, server)));

    match recent {
        Some((game, server)) => {
            *latest.borrow_mut() = Some((game.place_id, server.job_id.clone()));
            let game_name = display_game_name(game);
            let location = server
                .location
                .as_deref()
                .or(server.address.as_deref())
                .unwrap_or("Recent server");
            content.set_label("Rejoin Last Server");
            button.set_tooltip_text(Some(&format!("{game_name} · {location}")));
            button.set_visible(true);
            button.set_sensitive(
                state.can_play() && !state.busy() && !state.is_running(Client::Player),
            );
        }
        None => {
            *latest.borrow_mut() = None;
            button.set_visible(false);
        }
    }
}

pub fn recent_servers_card(state: &AppState) -> gtk::Box {
    let header_title = gtk::Label::builder()
        .label("RECENT SERVERS")
        .css_classes(["onca-hero-subtitle"])
        .xalign(0.0)
        .hexpand(true)
        .build();
    let header_hint = gtk::Label::builder()
        .label("Per-Game Preset · Quick Rejoin")
        .css_classes(["dimmed", "caption"])
        .build();
    let header = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();
    header.append(&header_title);
    header.append(&header_hint);

    let list = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .build();

    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["onca-card"])
        .width_request(560)
        .halign(gtk::Align::Center)
        .margin_top(10)
        .build();
    card.append(&header);
    card.append(&list);

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_REJOIN,
        glib::clone!(
            #[weak]
            list,
            move |state| populate_recent_list(&list, state)
        ),
    );

    card
}

fn populate_recent_list(list: &gtk::Box, state: &AppState) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    let history = state.server_history();
    if history.0.is_empty() {
        let empty = gtk::Label::builder()
            .label("No recent servers yet. Join any experience to unlock one-click Rejoin and per-game presets here.")
            .css_classes(["dimmed", "caption"])
            .wrap(true)
            .xalign(0.0)
            .build();
        list.append(&empty);
        return;
    }

    let can_join = state.can_play() && !state.busy() && !state.is_running(Client::Player);
    let saved_profiles = game_profiles::load();
    let mut profile_labels = vec!["Default"];
    for profile in HardwareProfile::ALL {
        profile_labels.push(profile.short_label());
    }

    for game in history.0.iter().take(4) {
        let name = gtk::Label::builder()
            .label(display_game_name(game))
            .css_classes(["heading"])
            .ellipsize(pango::EllipsizeMode::End)
            .xalign(0.0)
            .build();
        let detail_text = game
            .servers
            .first()
            .and_then(|s| s.location.as_deref().or(s.address.as_deref()))
            .unwrap_or("Saved session");
        let detail = gtk::Label::builder()
            .label(detail_text)
            .css_classes(["dimmed", "caption", "onca-tabular-mono"])
            .ellipsize(pango::EllipsizeMode::End)
            .xalign(0.0)
            .build();
        let labels = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .build();
        labels.append(&name);
        labels.append(&detail);

        let place_id = game.place_id;
        let selected_idx = saved_profiles
            .get(&place_id)
            .and_then(|p| HardwareProfile::ALL.iter().position(|item| item == p))
            .map_or(0, |idx| (idx + 1) as u32);
        let profile_picker = gtk::DropDown::builder()
            .model(&gtk::StringList::new(&profile_labels))
            .selected(selected_idx)
            .valign(gtk::Align::Center)
            .tooltip_text("Per-game graphics preset override (~/.config/onca/profiles.toml)")
            .build();
        profile_picker.connect_selected_notify(glib::clone!(
            #[weak]
            state,
            move |dropdown| {
                let sel = dropdown.selected();
                let picked = if sel == 0 {
                    None
                } else {
                    HardwareProfile::ALL.get((sel - 1) as usize).copied()
                };
                if let Err(error) = game_profiles::set(place_id, picked) {
                    state.report_error(&format!(
                        "Couldn't save ~/.config/onca/profiles.toml: {error:#}"
                    ));
                }
            }
        ));

        let row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .build();
        row.append(&labels);
        row.append(&profile_picker);

        if let Some(server) = game.servers.first() {
            let job_id = server.job_id.clone();
            let rejoin_btn = gtk::Button::builder()
                .label("Rejoin")
                .css_classes(["flat"])
                .valign(gtk::Align::Center)
                .sensitive(can_join)
                .build();
            rejoin_btn.connect_clicked(glib::clone!(
                #[weak]
                state,
                move |_| backend::rejoin_server(&state, place_id, &job_id)
            ));
            row.append(&rejoin_btn);
        }

        let play_btn = gtk::Button::builder()
            .label("Play")
            .css_classes(["suggested-action"])
            .valign(gtk::Align::Center)
            .sensitive(can_join)
            .build();
        play_btn.connect_clicked(glib::clone!(
            #[weak]
            state,
            move |_| backend::join_game(&state, place_id)
        ));
        row.append(&play_btn);

        list.append(&row);
    }
}

fn display_game_name(game: &PlayedGame) -> String {
    if game.name.is_empty() {
        format!("Place {}", game.place_id)
    } else {
        game.name.clone()
    }
}
