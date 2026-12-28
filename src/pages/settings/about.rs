use adw::prelude::*;

const ONCA_VERSION: &str = "0.2.0";
const BASE_VERSION: &str = env!("CARGO_PKG_VERSION");
const WEBSITE: &str = "https://silverjaghq.github.io/onca/";
const DISCORD: &str = "https://discord.gg/W8jXfngc8z";

pub fn show_about(parent: &impl IsA<gtk::Widget>) {
    let dialog = adw::AboutDialog::builder()
        .application_name("Onca")
        .application_icon(crate::APP_ID)
        .developer_name("Onca / QuadraHQ")
        .version(format!("{ONCA_VERSION} (base {BASE_VERSION})"))
        .website(WEBSITE)
        .license_type(gtk::License::MitX11)
        .comments("High-precision Roblox launcher and Vulkan post-processing runtime for Linux.")
        .build();
    dialog.add_link("Discord", DISCORD);
    dialog.present(Some(parent));
}
