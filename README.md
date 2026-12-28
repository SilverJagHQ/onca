<p align="center">
  <img src="data/icons/onca.svg" alt="Onca emblem" width="148">
</p>

<h1 align="center">O N C A</h1>

<p align="center">
  <strong>Run the native macOS Roblox client directly on Linux — Mach-O execution + Metal-to-Vulkan translation via <a href="https://github.com/SilverJagHQ/onca-engine">onca-engine</a>.</strong><br>
  No Wine · No Waydroid / Android container · No VM overhead.
</p>

<p align="center">
  Onca pairs a brushed-silver GTK4 / Libadwaita launcher with a custom Vulkan compute post-processing and low-latency Metal-to-Vulkan runtime built directly around the macOS Roblox client on Linux.
</p>

<p align="center">
  <code>NVIDIA Reflex (VK_NV_low_latency2)</code> ·
  <code>16× AF + Negative LOD Bias</code> ·
  <code>Linear-Light Lanczos-2 Supersampling + RCAS</code> ·
  <code>3D-Only VBAO</code> ·
  <code>Dual HDR/LDR AgX</code> ·
  <code>Live Insert Split-Screen Overlay</code>
</p>

<p align="center">
  <a href="https://github.com/SilverJagHQ/onca/releases">
    <img src="https://img.shields.io/github/v/release/SilverJagHQ/onca?style=flat-square&color=cbd5e1&labelColor=13161d" alt="Latest Release">
  </a>
  <a href="https://github.com/SilverJagHQ/onca/blob/main/LICENSE">
    <img src="https://img.shields.io/badge/license-MIT%20%2F%20GPL--3.0-94a3b8?style=flat-square&labelColor=13161d" alt="License">
  </a>
</p>

<p align="center">
  <a href="https://silverjaghq.github.io/onca/">Showcase Page</a> ·
  <a href="https://github.com/SilverJagHQ/onca/releases">Releases</a> ·
  <a href="https://github.com/SilverJagHQ/onca-engine">onca-engine (Vulkan Runtime)</a> ·
  <a href="#building-from-source">Build from Source</a>
</p>

---

## Quick Install (Userspace, No Root)

Downloads the latest `x86_64` release bundle (`quadra`, `quadra-web-window`, and `onca-engine` with SDL 3.4), verifies `SHA256SUMS` before extracting, installs into `~/.local`, and refreshes your desktop menu and icon caches:

```sh
curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash
```

Pass `--version v0.1.0` to pin a release, or `--uninstall` (`--purge` to also remove saved config/data):

```sh
curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash -s -- --uninstall
```

---

## Highlights

### Vulkan Graphics & Low-Latency Pipeline (`onca-engine`)

Built directly into the Metal-to-Vulkan compute pipeline with zero external hooks and live runtime tuning across NVIDIA, AMD, and Intel Linux GPUs:

- **Texture Crispness:** Configurable up to **16× Anisotropic Filtering**, dynamic negative **Mipmap LOD Bias** (automatically scaled with supersampling), and trilinear mip filtering upgrade — safely excluding shadow maps, LUTs, and 2D UI.
- **Supersampling, Resampling & Sharpening:** `1.00×`–`2.00×` internal render scaling downsampled in linear light via separable anti-ringing **Lanczos-2** into FP16, optional **FXAA 3.11** at native `1.00×`, and luma-preserving **AMD FidelityFX RCAS** with 2D UI/text edge protection and triangular IGN dithering.
- **3D-Only Ambient Occlusion (VBAO):** Visibility-Bitmask GTAO with `16×8` shared-memory depth tiling, Jimenez multi-bounce colored AO, emissive protection, depth-active draw filtering, temporal hysteresis, and a zero-stall GPU flat/UI-plane depth guard so 2D HUDs, score bars, and loading screens stay untouched.
- **Filmic Tone Mapping (AgX / AgX Punchy):** Dual HDR/LDR calibrated AgX with ratio-preserving LDR expansion, a C¹ pre-inset highlight shoulder, and GPU temporal glare hue-anchoring to prevent color shifts during sudden dark-to-bright eye-adaptation spikes.
- **Low Latency & Clean Presentation:** Native **NVIDIA Reflex (`VK_NV_low_latency2`)** with automatic fallback frame pacing on non-Reflex GPUs, runtime present mode switching (`Mailbox`, `Immediate`, `FIFO`), and crisp edge-to-edge 90° window presentation (`window_corners` opt-in).
- **In-Game `Insert` Overlay:** Frosted-glass Vulkan compute HUD with real-time FPS/frametime graph, live sliders, interactive **Before / After** split-screen divider, and instant sync to `~/.config/onca/rtx_ultra.toml`.

### Launcher & Desktop Experience

- **Obsidian & Brushed-Silver GTK4/Libadwaita UI:** Smooth GPU transitions, persistent shared-element emblem morph, **Recent Games / Rejoin Last Server** directly on the dashboard, and full **Settings ↔ In-Game Overlay** synchronization.
- **First-Run Setup Wizard & Procedural DSP Chime:** Hardware profiles (`RTX Ultra`, `Competitive 165Hz`, `Laptop / iGPU`), display sync & desktop protocol (`roblox-player://`) setup, smooth `GtkDrawingArea` intro animation, and a synthesized 48 kHz stereo startup chime (zero external copyrighted audio).
- **Roblox Settings & NVIDIA WebKitGTK Fixes:** Syncs FPS cap and manual maximum graphics into `GlobalBasicSettings_13.xml` on launch, and automatically applies `WEBKIT_DISABLE_DMABUF_RENDERER=1` (keeping compositing enabled) on NVIDIA systems to prevent flicker and anti-bot "Press & Hold" freezes.

---

## Building from Source

### Prerequisites

- **Rust** toolchain (`rustup`, Rust 1.99+ for `onca-engine`)
- **GTK 4.18+**, **Libadwaita 1.9+**, `gtk4-layer-shell`, **WebKitGTK 6.0**, **SDL 3.4+**, **Vulkan** headers/loader, **shaderc** (`glslc` + `spirv-val`, only needed if editing GLSL shaders), `pkg-config`, `cmake`, `ninja`, `clang`/`gcc`

<details>
<summary>Distribution package hints</summary>

- **Arch / CachyOS:** `git rustup cmake ninja clang pkgconf vulkan-headers vulkan-icd-loader shaderc spirv-tools gtk4 libadwaita gtk4-layer-shell webkitgtk-6.0 sdl3`
- **Fedora:** `git cmake ninja-build clang pkgconf-pkg-config vulkan-headers vulkan-loader-devel glslc spirv-tools gtk4-devel libadwaita-devel gtk4-layer-shell-devel webkitgtk6.0-devel SDL3-devel`
- **Debian / Ubuntu (testing/sid with SDL 3.4+):** `git build-essential cmake ninja-build clang pkg-config libvulkan-dev glslc spirv-tools libgtk-4-dev libadwaita-1-dev libgtk4-layer-shell-dev libwebkitgtk-6.0-dev libsdl3-dev`

</details>

### 1. Build `onca-engine` (Vulkan Runtime)

```sh
git clone https://github.com/SilverJagHQ/onca-engine.git ~/Projects/rosemary-fork
cd ~/Projects/rosemary-fork
cargo build --release --locked --package rosemary --bin rosemary
```

### 2. Build & Run `onca` (Launcher)

```sh
git clone https://github.com/SilverJagHQ/onca.git ~/Projects/Quadra
cd ~/Projects/Quadra
cargo build --release --workspace --locked
./target/release/quadra
```

Onca automatically detects `~/Projects/rosemary-fork/target/release/rosemary` (for source builds) and `~/.local/share/onca/engine/bin/rosemary` (for `install.sh` installs), while still allowing custom runner paths in Settings. Press **`Insert`** in-game to open the live tuning overlay.

---

## Configuration

All live graphics and latency settings are stored in `~/.config/onca/rtx_ultra.toml` and stay synchronized between the launcher Settings page and the in-game `Insert` overlay.

---

## Attribution & License

- **Onca Launcher** (`SilverJagHQ/onca`) is licensed under the **MIT License** ([LICENSE](LICENSE)), forked from [QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra) (MIT).
- **Onca Engine** (`SilverJagHQ/onca-engine`) is licensed under the **GNU General Public License v3.0 (GPL-3.0)**, forked from [QuadraHQ/rosemary-fork](https://github.com/QuadraHQ/rosemary-fork) and upstream [microlift/rosemary](https://github.com/microlift/rosemary) (GPL-3.0).
