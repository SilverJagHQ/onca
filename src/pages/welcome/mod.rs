use crate::backend::rtx_config::{
    self, HardwareProfile, RtxPresentMode, RtxReflexMode, RtxUltraConfig,
};
use crate::backend::startup_chime::{self, ChimeHandle};
use crate::backend::{self, Handler, Shortcut};
use crate::components::onca_intro::{EmblemMode, OncaEmblem};
use crate::state::AppState;
use crate::utils::is_running_in_flatpak;
use adw::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub fn welcome_view(state: &AppState, emblem: &OncaEmblem) -> gtk::Widget {
    let chime_handle = Rc::new(RefCell::new(None::<ChimeHandle>));
    let welcome_active = Rc::new(Cell::new(false));

    let stages = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .transition_duration(260)
        .hexpand(true)
        .vexpand(true)
        .build();

    let intro_stage = build_intro_stage(emblem, &stages, &chime_handle);
    let wizard_stage = build_wizard_stage(state, &stages, emblem, &chime_handle);
    stages.add_named(&intro_stage, Some("intro"));
    stages.add_named(&wizard_stage, Some("wizard"));
    stages.set_visible_child_name("intro");

    let audio_controls = build_audio_controls(state, &chime_handle);

    let overlay = gtk::Overlay::builder()
        .css_classes(["onca-welcome-root"])
        .hexpand(true)
        .vexpand(true)
        .child(&stages)
        .build();
    overlay.add_overlay(&audio_controls);

    let start_welcome_once = {
        let emblem = emblem.clone();
        let chime_handle = Rc::clone(&chime_handle);
        let welcome_active = Rc::clone(&welcome_active);
        let stages = stages.clone();
        move |state: &AppState| {
            if state.welcome_open() {
                if !welcome_active.replace(true) {
                    stages.set_visible_child_name("intro");
                    emblem.replay_hero_intro();
                    stop_chime(&chime_handle);
                    if !state.startup_chime_muted() {
                        chime_handle.replace(Some(startup_chime::play()));
                    }
                }
            } else {
                welcome_active.set(false);
                stop_chime(&chime_handle);
            }
        }
    };

    let trigger_on_notify = start_welcome_once.clone();
    state.connect_notify_local(Some("welcome-open"), move |state, _| {
        trigger_on_notify(state);
    });

    overlay.connect_map(glib::clone!(
        #[weak]
        state,
        move |_| {
            if state.welcome_open() {
                start_welcome_once(&state);
            }
        }
    ));

    overlay.connect_unmap({
        let chime_handle = Rc::clone(&chime_handle);
        let welcome_active = Rc::clone(&welcome_active);
        move |_| {
            welcome_active.set(false);
            stop_chime(&chime_handle);
        }
    });

    overlay.upcast()
}

fn stop_chime(handle: &Rc<RefCell<Option<ChimeHandle>>>) {
    if let Some(running) = handle.borrow_mut().take() {
        running.stop();
    }
}

fn build_audio_controls(
    state: &AppState,
    chime_handle: &Rc<RefCell<Option<ChimeHandle>>>,
) -> gtk::Box {
    let replay_chime_button = gtk::Button::builder()
        .icon_name("media-playback-start-symbolic")
        .tooltip_text("Replay startup chime")
        .css_classes(["onca-mute-btn", "onca-chime-replay-btn"])
        .build();
    replay_chime_button.connect_clicked({
        let chime_handle = Rc::clone(chime_handle);
        move |_| {
            stop_chime(&chime_handle);
            chime_handle.replace(Some(startup_chime::play()));
        }
    });

    let content = adw::ButtonContent::new();
    let mute_button = gtk::Button::builder()
        .child(&content)
        .css_classes(["onca-mute-btn"])
        .build();

    let update_label = move |muted: bool, content: &adw::ButtonContent, button: &gtk::Button| {
        if muted {
            content.set_icon_name("audio-volume-muted-symbolic");
            content.set_label("Muted");
            button.set_tooltip_text(Some("Unmute startup chime"));
        } else {
            content.set_icon_name("audio-volume-high-symbolic");
            content.set_label("Sound");
            button.set_tooltip_text(Some("Mute startup chime"));
        }
    };

    update_label(state.startup_chime_muted(), &content, &mute_button);
    state.connect_notify_local(
        Some("startup-chime-muted"),
        glib::clone!(
            #[weak]
            content,
            #[weak]
            mute_button,
            move |state, _| update_label(state.startup_chime_muted(), &content, &mute_button)
        ),
    );

    mute_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[strong]
        chime_handle,
        move |_| {
            let next_muted = !state.startup_chime_muted();
            state.set_startup_chime_muted(next_muted);
            if next_muted {
                stop_chime(&chime_handle);
            } else {
                stop_chime(&chime_handle);
                chime_handle.replace(Some(startup_chime::play()));
            }
        }
    ));

    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .halign(gtk::Align::End)
        .valign(gtk::Align::Start)
        .margin_top(18)
        .margin_end(20)
        .build();
    bar.append(&replay_chime_button);
    bar.append(&mute_button);
    bar
}

fn build_intro_stage(
    emblem: &OncaEmblem,
    stages: &gtk::Stack,
    chime_handle: &Rc<RefCell<Option<ChimeHandle>>>,
) -> gtk::Box {
    let hero_anchor = gtk::Box::builder()
        .width_request(440)
        .height_request(310)
        .hexpand(true)
        .vexpand(false)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .can_target(false)
        .build();
    emblem.set_hero_anchor(&hero_anchor);

    let tagline = gtk::Label::builder()
        .label("High-Precision Vulkan Roblox Runtime for Linux")
        .css_classes(["onca-hero-subtitle"])
        .margin_top(4)
        .build();

    let start_content = adw::ButtonContent::builder()
        .label("Get Started")
        .icon_name("go-next-symbolic")
        .build();
    let start_button = gtk::Button::builder()
        .child(&start_content)
        .css_classes(["onca-launch-btn"])
        .halign(gtk::Align::Center)
        .margin_top(26)
        .build();
    start_button.connect_clicked(glib::clone!(
        #[weak]
        stages,
        #[strong]
        emblem,
        #[strong]
        chime_handle,
        move |_| {
            stop_chime(&chime_handle);
            stages.set_visible_child_name("wizard");
            emblem.set_mode(EmblemMode::WelcomeWizard);
        }
    ));

    let hint = gtk::Label::builder()
        .label("Click Get Started anytime to skip into setup")
        .css_classes(["dimmed", "caption"])
        .margin_top(10)
        .build();

    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .vexpand(true)
        .spacing(4)
        .build();
    column.append(&hero_anchor);
    column.append(&tagline);
    column.append(&start_button);
    column.append(&hint);
    column
}

fn build_wizard_stage(
    state: &AppState,
    stages: &gtk::Stack,
    emblem: &OncaEmblem,
    chime_handle: &Rc<RefCell<Option<ChimeHandle>>>,
) -> gtk::Widget {
    let selected_profile = Rc::new(Cell::new(HardwareProfile::UltraQuality));
    let draft_config = Rc::new(RefCell::new(HardwareProfile::UltraQuality.config()));
    let draft_force_max = Rc::new(Cell::new(true));
    let syncing = Rc::new(Cell::new(false));

    let heading = gtk::Label::builder()
        .label("Onca Setup")
        .css_classes(["onca-wizard-title"])
        .halign(gtk::Align::Start)
        .build();
    let subheading = gtk::Label::builder()
        .label("Choose a baseline profile and display sync settings. Everything stays live-tunable in-game via Insert.")
        .css_classes(["dimmed"])
        .wrap(true)
        .xalign(0.0)
        .build();

    let profile_grid = gtk::Grid::builder()
        .column_spacing(8)
        .row_spacing(8)
        .column_homogeneous(true)
        .build();

    let fps_adjustment = gtk::Adjustment::new(0.0, 0.0, 360.0, 5.0, 30.0, 0.0);
    let fps_row = adw::SpinRow::builder()
        .title("FPS Cap")
        .subtitle("0 leaves framerate uncapped; synced to Roblox FramerateCap on launch")
        .adjustment(&fps_adjustment)
        .digits(0)
        .build();

    let present_labels: Vec<&str> = RtxPresentMode::ALL.iter().map(|m| m.label()).collect();
    let present_row = adw::ComboRow::builder()
        .title("Present Mode / V-Sync")
        .subtitle("Auto / Mailbox is tear-free; Immediate gives lowest latency")
        .model(&gtk::StringList::new(&present_labels))
        .selected(RtxPresentMode::Auto.index())
        .build();

    let reflex_labels: Vec<&str> = RtxReflexMode::ALL.iter().map(|m| m.label()).collect();
    let reflex_row = adw::ComboRow::builder()
        .title("NVIDIA Reflex (VK_NV_low_latency2)")
        .subtitle("Minimizes render queue latency when VK_NV_low_latency2 is supported")
        .model(&gtk::StringList::new(&reflex_labels))
        .selected(RtxReflexMode::Boost.index())
        .build();

    let max_graphics_row = adw::SwitchRow::builder()
        .title("Force Roblox Manual Max Graphics (10/10)")
        .subtitle("Switches Roblox from Automatic to Manual max quality before launch")
        .active(true)
        .build();

    let sync_rows_from_draft = {
        let draft_config = Rc::clone(&draft_config);
        let draft_force_max = Rc::clone(&draft_force_max);
        let syncing = Rc::clone(&syncing);
        let fps_row = fps_row.clone();
        let present_row = present_row.clone();
        let reflex_row = reflex_row.clone();
        let max_graphics_row = max_graphics_row.clone();
        move || {
            syncing.set(true);
            let cfg = *draft_config.borrow();
            fps_row.set_value(f64::from(cfg.fps_limit));
            present_row.set_selected(cfg.present_mode.index());
            reflex_row.set_selected(cfg.reflex_mode.index());
            max_graphics_row.set_active(draft_force_max.get());
            syncing.set(false);
        }
    };

    fps_row.connect_value_notify({
        let draft_config = Rc::clone(&draft_config);
        let syncing = Rc::clone(&syncing);
        move |row| {
            if !syncing.get() {
                draft_config.borrow_mut().fps_limit = row.value().round() as u32;
            }
        }
    });
    present_row.connect_selected_notify({
        let draft_config = Rc::clone(&draft_config);
        let syncing = Rc::clone(&syncing);
        move |row| {
            if !syncing.get() {
                draft_config.borrow_mut().present_mode = RtxPresentMode::from_index(row.selected());
            }
        }
    });
    reflex_row.connect_selected_notify({
        let draft_config = Rc::clone(&draft_config);
        let syncing = Rc::clone(&syncing);
        move |row| {
            if !syncing.get() {
                draft_config.borrow_mut().reflex_mode = RtxReflexMode::from_index(row.selected());
            }
        }
    });
    max_graphics_row.connect_active_notify({
        let draft_force_max = Rc::clone(&draft_force_max);
        let syncing = Rc::clone(&syncing);
        move |row| {
            if !syncing.get() {
                draft_force_max.set(row.is_active());
            }
        }
    });

    let mut profile_buttons: Vec<(HardwareProfile, gtk::Button)> = Vec::new();
    for (idx, profile) in HardwareProfile::ALL.into_iter().enumerate() {
        let title_label = gtk::Label::builder()
            .label(profile.title())
            .css_classes(["heading"])
            .xalign(0.0)
            .build();
        let desc_label = gtk::Label::builder()
            .label(profile.subtitle())
            .css_classes(["dimmed", "caption"])
            .wrap(true)
            .xalign(0.0)
            .build();
        let inner = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(3)
            .build();
        inner.append(&title_label);
        inner.append(&desc_label);

        let card = gtk::Button::builder()
            .child(&inner)
            .css_classes(["onca-profile-card"])
            .hexpand(true)
            .build();
        if profile == HardwareProfile::UltraQuality {
            card.add_css_class("onca-profile-selected");
        }
        profile_grid.attach(&card, (idx % 2) as i32, (idx / 2) as i32, 1, 1);
        profile_buttons.push((profile, card));
    }

    let profile_buttons = Rc::new(profile_buttons);
    for (profile, card) in profile_buttons.iter() {
        let profile = *profile;
        let selected_profile = Rc::clone(&selected_profile);
        let draft_config = Rc::clone(&draft_config);
        let draft_force_max = Rc::clone(&draft_force_max);
        let profile_buttons = Rc::clone(&profile_buttons);
        let sync_rows = sync_rows_from_draft.clone();
        card.connect_clicked(move |_| {
            selected_profile.set(profile);
            *draft_config.borrow_mut() = profile.config();
            draft_force_max.set(profile.prefers_max_roblox_graphics());
            for (item_profile, button) in profile_buttons.iter() {
                if *item_profile == profile {
                    button.add_css_class("onca-profile-selected");
                } else {
                    button.remove_css_class("onca-profile-selected");
                }
            }
            sync_rows();
        });
    }

    let sync_group = adw::PreferencesGroup::builder()
        .title("Display, Sync &amp; Latency")
        .build();
    sync_group.add(&fps_row);
    sync_group.add(&present_row);
    sync_group.add(&reflex_row);
    sync_group.add(&max_graphics_row);

    let integration_group = adw::PreferencesGroup::builder()
        .title("Desktop Integration &amp; Runtime")
        .build();
    let protocol_row = adw::SwitchRow::builder()
        .title("Handle roblox-player:// &amp; roblox:// links")
        .subtitle("Open Roblox web Play buttons directly through Onca")
        .active(backend::handler_is_enabled(Handler::RobloxLinks) || !is_running_in_flatpak())
        .sensitive(!is_running_in_flatpak())
        .build();
    let shortcut_row = adw::SwitchRow::builder()
        .title("Add Onca to application menu")
        .subtitle("Installs the Onca launcher icon in your desktop menu")
        .active(backend::has_shortcut(Shortcut::Quadra) || !is_running_in_flatpak())
        .sensitive(!is_running_in_flatpak())
        .build();

    let engine_subtitle = if backend::onca_rosemary_executable().is_file() {
        format!(
            "Custom fork active: {}",
            crate::utils::path_for_display(&backend::onca_rosemary_executable())
        )
    } else {
        "Using default runner (custom rosemary-fork not found)".to_owned()
    };
    let engine_row = adw::ActionRow::builder()
        .title("Graphics Engine")
        .subtitle(engine_subtitle)
        .use_markup(false)
        .build();
    integration_group.add(&protocol_row);
    integration_group.add(&shortcut_row);
    integration_group.add(&engine_row);

    let replay_button = gtk::Button::builder()
        .label("Replay Intro")
        .css_classes(["onca-rejoin-btn"])
        .build();
    replay_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        stages,
        #[strong]
        emblem,
        #[strong]
        chime_handle,
        move |_| {
            stages.set_visible_child_name("intro");
            emblem.replay_hero_intro();
            stop_chime(&chime_handle);
            if !state.startup_chime_muted() {
                chime_handle.replace(Some(startup_chime::play()));
            }
        }
    ));

    let finish_content = adw::ButtonContent::builder()
        .label("Enter Onca")
        .icon_name("object-select-symbolic")
        .build();
    let finish_button = gtk::Button::builder()
        .child(&finish_content)
        .css_classes(["onca-launch-btn"])
        .build();
    finish_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        #[weak]
        protocol_row,
        #[weak]
        shortcut_row,
        #[strong]
        draft_config,
        #[strong]
        draft_force_max,
        #[strong]
        chime_handle,
        move |_| {
            stop_chime(&chime_handle);
            let cfg: RtxUltraConfig = *draft_config.borrow();
            if let Err(error) = rtx_config::save(&cfg) {
                state.report_error(&format!("Couldn't save RTX Ultra settings: {error:#}"));
            }
            state.set_force_max_roblox_graphics(draft_force_max.get());
            if backend::onca_rosemary_executable().is_file() {
                state.set_runner(backend::ONCA_RUNNER);
            }
            if !is_running_in_flatpak() {
                if protocol_row.is_active() != backend::handler_is_enabled(Handler::RobloxLinks) {
                    backend::set_handler_enabled(
                        &state,
                        Handler::RobloxLinks,
                        protocol_row.is_active(),
                    );
                }
                if shortcut_row.is_active() && !backend::has_shortcut(Shortcut::Quadra) {
                    backend::add_shortcut(&state, Shortcut::Quadra);
                }
            }
            state.set_rtx_config_revision(state.rtx_config_revision().wrapping_add(1));
            state.set_welcome_completed(true);
            state.set_welcome_open(false);
        }
    ));

    let actions = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk::Align::End)
        .margin_top(8)
        .margin_bottom(24)
        .build();
    actions.append(&replay_button);
    actions.append(&finish_button);

    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(16)
        .margin_top(52)
        .margin_bottom(16)
        .margin_start(20)
        .margin_end(20)
        .build();
    body.append(&heading);
    body.append(&subheading);
    body.append(&profile_grid);
    body.append(&sync_group);
    body.append(&integration_group);
    body.append(&actions);

    let clamp = adw::Clamp::builder().maximum_size(640).child(&body).build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&clamp)
        .build()
        .upcast()
}
