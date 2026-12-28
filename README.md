<p align="center">
  <img src="data/icons/onca.svg" alt="Onca emblem" width="148">
</p>

<h1 align="center">O N C A</h1>

<p align="center">
  <strong>Run the native macOS Roblox client directly on Linux — Mach-O execution + Metal-to-Vulkan translation via <a href="https://github.com/SilverJagHQ/onca-engine">onca-engine</a>.</strong><br>
  No Wine · No Waydroid / Android container · No VM overhead.
</p>

<p align="center">
  Onca pairs a brushed-silver GTK4 / Libadwaita launcher with a custom Vulkan compute post-processing, spatial upscaling, and low-latency Metal-to-Vulkan runtime built directly around the macOS Roblox client on Linux.
</p>

<p align="center">
  <code>NVIDIA Reflex (VK_NV_low_latency2)</code> ·
  <code>FSR 1 / SGSR 1 / Catmull-Rom + DRS</code> ·
  <code>Lanczos-2 / Mitchell SSAA + RCAS</code> ·
  <code>16× AF + Clamped LOD Bias</code> ·
  <code>3D-Only VBAO</code> ·
  <code>Dual HDR/LDR AgX + Vibrance</code> ·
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
  <a href="#presets">8 Presets</a> ·
  <a href="#building-from-source">Build from Source</a>
</p>

---

## Quick Install (Userspace, No Root)

Downloads the latest `x86_64` release bundle (`quadra`, `quadra-web-window`, and `onca-engine` with SDL 3.4), verifies `SHA256SUMS` before extracting, installs into `~/.local`, and refreshes your desktop menu and icon caches:

```sh
curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash
```

Pass `--version v0.2.0` to pin a release, or `--uninstall` (`--purge` to also remove saved config/data):

```sh
curl -fsSL https://raw.githubusercontent.com/SilverJagHQ/onca/main/install.sh | bash -s -- --uninstall
```

---

## Highlights

### Vulkan Graphics, Upscaling & Low-Latency Pipeline (`onca-engine`)

Built directly into the Metal-to-Vulkan compute pipeline with zero external hooks and live runtime tuning across NVIDIA, AMD, and Intel Linux GPUs (desktop, laptop, integrated GPUs, and handhelds):

- **Selectable Spatial Upscalers (`0.50×`–`0.99×`):** Single-pass linear-light reconstruction feeding straight into FP16 and luma-preserving **RCAS** with zero extra full-screen passes:
  - **FSR 1 (EASU):** 12-tap directional edge-adaptive spatial upscaler in linear light.
  - **SGSR 1 (Qualcomm GSR 1):** Ultra-fast 5-texture-op (`4× textureGather` + `1× bilinear`) edge-directed luma/chroma upscaler tailored for integrated GPUs and handhelds.
  - **Catmull-Rom (16-Tap):** Linear-light bicubic filter clamped to the local `2×2` min/max neighborhood for clean UI and stylized maps.
- **Supersampling Filters (`1.01×`–`2.00×`) & Native Spatial AA (`1.00×`):** Separable anti-ringing **Lanczos-2** or zero-trig soft filmic **Mitchell-Netravali** (`B=1/3, C=1/3`) downsampling, upgraded **FXAA 3.11** with 2D high-contrast text preservation at `1.00×`, and luma-preserving **AMD FidelityFX RCAS** with 2D UI step-edge guard, triangular IGN dithering, and optional **Film Grain & Deband** (zero-cost bypass at `0.00`).
- **Dynamic Resolution Scaling (DRS):** Rolling frametime-driven `auto_scale` (`60` / `90` / `120` / `144` / `165` / custom target FPS) with asymmetric step cooldowns (`1.5s` down / `3.0s` up) and a frametime deadband so resolution never oscillates frame-to-frame.
- **Texture Crispness:** Configurable up to **16× Anisotropic Filtering**, dynamic negative **Mipmap LOD Bias** (deepening on SSAA and safely clamping during upscaling to eliminate sub-pixel shimmer), and trilinear mip upgrades — safely excluding shadow maps, LUTs, and 2D UI.
- **3D-Only Ambient Occlusion (VBAO):** Visibility-Bitmask GTAO with `16×8` shared-memory depth tiling, Jimenez multi-bounce colored AO, emissive protection, depth-active draw filtering, temporal hysteresis, and a zero-stall GPU flat/UI-plane depth guard (switching to zero-write `STATS_ONLY` depth probing when VBAO is off).
- **Filmic Tone Mapping (AgX / AgX Punchy) & 3D Skin-Safe Vibrance:** Dual HDR/LDR calibrated AgX with ratio-preserving LDR expansion, a C¹ pre-inset highlight shoulder, GPU temporal glare hue-anchoring, and optional skin-tone / highlight-safe 3D **Vibrance** (leaving 2D HUD colors untouched).
- **Low Latency & Clean Presentation:** Native **NVIDIA Reflex (`VK_NV_low_latency2`)** with automatic fallback frame pacing on non-Reflex GPUs, runtime present-mode overrides (`Auto`, `Mailbox`, `Immediate`, `FIFO`), and crisp edge-to-edge 90° window presentation (`window_corners` opt-in).
- **3-Tab In-Game `Insert` Overlay:** Frosted-glass Vulkan compute HUD with live mode badges (`FSR 0.67x`, `SGSR 0.59x`, `NATIVE 1.00x`, `SSAA 1.50x`, `DRS`), real-time FPS/frametime graph, 8 one-click presets, interactive **Before / After** split-screen divider, and instant sync to `~/.config/onca/rtx_ultra.toml`.

### Launcher, Per-Game Profiles & Desktop Experience

- **Obsidian & Brushed-Silver GTK4/Libadwaita UI:** Smooth GPU transitions, persistent shared-element emblem morph, Dashboard quick preset picker + live mode badges, **Recent Games / Rejoin Last Server**, and full **Settings ↔ In-Game Overlay** synchronization.
- **Per-Game Profile Overrides (`~/.config/onca/profiles.toml`):** Assign any of the 8 presets per Roblox `PlaceId` directly from Recent Servers cards — Onca applies the override automatically via `ONCA_PRESET` and syncs `GlobalBasicSettings_13.xml` on launch without altering your global settings.
- **First-Run Setup Wizard & Procedural DSP Chime:** All 8 presets selectable during setup, display sync & desktop protocol (`roblox-player://`) integration, smooth `GtkDrawingArea` intro animation, and a synthesized 48 kHz stereo startup chime (zero external copyrighted audio).
- **Roblox Settings & NVIDIA WebKitGTK Fixes:** Syncs FPS cap and manual maximum graphics into `GlobalBasicSettings_13.xml` on launch, and automatically applies `WEBKIT_DISABLE_DMABUF_RENDERER=1` (keeping compositing enabled) on NVIDIA systems to prevent flicker and anti-bot "Press & Hold" freezes.

---

<a id="presets"></a>
## 8 One-Click Presets

Available across the Setup Wizard, Settings, Dashboard quick picker, Recent Servers per-game overrides, and the in-game `Insert` overlay:

| Preset | Scale & Filter | Sharpen / AA | 3D Scene | Textures & Sync |
| :--- | :--- | :--- | :--- | :--- |
| **Cinema SSAA (2.00×)** | `2.00×` Lanczos-2 | RCAS `25%` | VBAO + AgX Punchy | `16×` AF, `-0.75` LOD, Reflex Boost |
| **Ultra Quality (1.50×)** | `1.50×` Lanczos-2 | RCAS `35%` | VBAO + AgX Punchy | `16×` AF, `-0.75` LOD, Reflex Boost |
| **Balanced Visuals** | `1.00×` Native | Text-Safe FXAA + RCAS `35%` | VBAO + AgX | `16×` AF, `-0.50` LOD, Reflex On |
| **Competitive Low-Latency** | `1.00×` Native | RCAS `20%` | VBAO Off, AgX Off | `16×` AF, Immediate, Reflex Boost |
| **FSR Quality** | `0.67×` FSR 1 (EASU) | RCAS `40%` | VBAO Off, AgX | `8×` AF, `-0.50` LOD, Reflex On |
| **SGSR Performance** | `0.59×` SGSR 1 | RCAS `45%` | VBAO Off, AgX Off | `4×` AF, `-0.50` LOD (iGPU / handheld) |
| **Handheld 60Hz** | `0.67×` SGSR 1 | RCAS `35%` | VBAO Off, AgX Off | `4×` AF, `60` FPS cap, FIFO |
| **Ultra Performance** | `0.50×` SGSR 1 | RCAS `55%` | VBAO Off, AgX Off | `4×` AF, `-0.50` LOD (max FPS) |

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

- **Global settings:** `~/.config/onca/rtx_ultra.toml` (live-synced between launcher Settings and the in-game `Insert` overlay).
- **Per-game overrides:** `~/.config/onca/profiles.toml` (maps Roblox `PlaceId` to any preset ID).

---

## Attribution & License

- **Onca Launcher** (`SilverJagHQ/onca`) is licensed under the **MIT License** ([LICENSE](LICENSE)), forked from [QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra) (MIT).
- **Onca Engine** (`SilverJagHQ/onca-engine`) is licensed under the **GNU General Public License v3.0 (GPL-3.0)**, forked from [QuadraHQ/rosemary-fork](https://github.com/QuadraHQ/rosemary-fork) and upstream [microlift/rosemary](https://github.com/microlift/rosemary) (GPL-3.0).
