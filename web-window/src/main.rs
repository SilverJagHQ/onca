mod browser;
mod connection;
mod cookies;
mod page;
mod protocol;

use anyhow::Context;
use browser::Browser;
use connection::Incoming;
use gtk::glib;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const APP_ID: &str = "org.quadrahq.Quadra";
const USAGE: &str = "Usage: quadra-web-window <socket> <data directory>";
const WEBKIT_DISABLE_DMABUF_VARIABLE: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
const NVIDIA_PCI_VENDOR: &str = "0x10de";
const PCI_DISPLAY_CLASS_PREFIX: &str = "0x03";

fn has_nvidia_gpu() -> bool {
    if Path::new("/dev/nvidiactl").exists() || Path::new("/proc/driver/nvidia/version").exists() {
        return true;
    }
    let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        let vendor = fs::read_to_string(path.join("vendor")).unwrap_or_default();
        let class = fs::read_to_string(path.join("class")).unwrap_or_default();
        vendor.trim().eq_ignore_ascii_case(NVIDIA_PCI_VENDOR)
            && class.trim().starts_with(PCI_DISPLAY_CLASS_PREFIX)
    })
}

fn configure_nvidia_webkit_renderer() {
    if env::var_os(WEBKIT_DISABLE_DMABUF_VARIABLE).is_none() && has_nvidia_gpu() {
        unsafe {
            env::set_var(WEBKIT_DISABLE_DMABUF_VARIABLE, "1");
        }
    }
}

fn main() -> anyhow::Result<()> {
    configure_nvidia_webkit_renderer();

    let mut arguments = env::args_os().skip(1).map(PathBuf::from);
    let (Some(socket), Some(data_directory)) = (arguments.next(), arguments.next()) else {
        anyhow::bail!(USAGE);
    };

    glib::set_prgname(Some(APP_ID));
    adw::init().context("Couldn't open a display for web pages")?;

    let incoming = connection::listen(&socket)
        .with_context(|| format!("Couldn't listen on {}", socket.display()))?;
    let browser = Browser::new(&data_directory)?;
    let main_loop = glib::MainLoop::new(None, false);

    glib::spawn_future_local(async move {
        while let Ok(incoming) = incoming.recv().await {
            match incoming {
                Incoming::Connected(reply) => browser.connected(reply),
                Incoming::Request(request) => browser.handle(request),
                Incoming::Disconnected => browser.disconnected(),
            }
        }
    });

    main_loop.run();
    Ok(())
}
