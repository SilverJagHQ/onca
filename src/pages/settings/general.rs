use super::account::account_group;
use super::appearance::appearance_group;
use super::bound_rows::{choice_row, switch_row};
use super::discord_access::ask_for_discord_access_when_turned_on;
use super::interface::interface_row;
use super::rosemary_options::{graphics_group, input_group};
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use crate::state::{AppState, LaunchMode};
use adw::prelude::*;
use gtk::glib;

pub fn general_section(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::builder().title("Onca").build();

    let replay_welcome_button = gtk::Button::builder()
        .label("Replay")
        .valign(gtk::Align::Center)
        .css_classes(["pill"])
        .build();
    replay_welcome_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| state.set_welcome_open(true)
    ));
    let replay_welcome_row = adw::ActionRow::builder()
        .title("Replay Welcome &amp; Setup Wizard")
        .subtitle("Replay the leaping jaguar intro, startup chime, and hardware setup")
        .activatable_widget(&replay_welcome_button)
        .build();
    replay_welcome_row.add_suffix(&replay_welcome_button);

    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", "When Onca starts");
    launch_mode_row.set_subtitle("Settings stay available from the system tray");

    let run_in_background_row = switch_row(state, "run-in-background", "Run in the background");
    run_in_background_row.set_subtitle("Keep Onca in the system tray after its window closes");

    let mute_chime_row = switch_row(state, "startup-chime-muted", "Mute startup chime");
    mute_chime_row.set_subtitle("Silence the procedural welcome audio on first launch or replay");

    let advanced_row = switch_row(state, "advanced-settings-visible", "Advanced settings");
    advanced_row.set_subtitle("Only enable if you know what you're doing.");

    group.add(&launcher_version_row(state));
    group.add(&replay_welcome_row);
    group.add(&launch_mode_row);
    group.add(&interface_row(state));
    group.add(&run_in_background_row);
    group.add(&mute_chime_row);
    group.add(&advanced_row);

    let discord_rich_presence_row =
        switch_row(state, "discord-rich-presence", "Show what you're playing");
    discord_rich_presence_row
        .set_subtitle("Show the Roblox game you're in on your Discord profile");
    ask_for_discord_access_when_turned_on(&discord_rich_presence_row);

    let discord_group = adw::PreferencesGroup::builder().title("Discord").build();
    discord_group.add(&discord_rich_presence_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section.append(&appearance_group(state));
    section.append(&discord_group);
    section.append(&graphics_group(state));
    section.append(&input_group(state));

    section.append(&session_group(state));
    section.append(&account_group(state));
    section.append(&support_group(state));

    section
}
