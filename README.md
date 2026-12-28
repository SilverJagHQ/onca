<p align="center">
  <img src="data/icons/onca.svg" alt="Onca emblem" width="148">
</p>

<h1 align="center">O N C A</h1>

<p align="center">
  <strong>High-precision Vulkan Roblox launcher and graphics pipeline for Linux.</strong><br>
  GTK4 / Libadwaita launcher paired with <a href="https://github.com/silverjagHQ/onca-engine">onca-engine</a>.
</p>

<p align="center">
  <a href="https://silverjaghq.github.io/onca/">Showcase Page</a> ·
  <a href="https://github.com/silverjagHQ/onca-engine">onca-engine (Vulkan Runtime)</a> ·
  <a href="#building-from-source">Build Instructions</a>
</p>

---

## Highlights

### Vulkan Graphics & Low-Latency Pipeline (`onca-engine`)

Built directly into the Metal-to-Vulkan compute pipeline with zero external hooks and full runtime tuning for NVIDIA, AMD, and Intel Linux GPUs:

- **Texture Crispness:** Configurable up to **16× Anisotropic Filtering**, dynamic negative **Mipmap LOD Bias** (automatically scaled with supersampling), and trilinear mip filtering upgrade — safely excluding shadow maps, LUTs, and 2D UI.
- **Supersampling, Resampling & Sharpening:** `1.00×`–`2.00×` internal render scaling downsampled in linear light via separable anti-ringing **Lanczos-2** into FP16, optional **FXAA 3.11** at native `1.00×`, and luma-preserving **AMD FidelityFX RCAS** with 2D UI/text edge protection and triangular IGN dithering.
- **3D-Only Ambient Occlusion (VBAO):** Visibility-Bitmask GTAO with `16×8` shared-memory depth tiling, Jimenez multi-bounce colored AO, emissive protection, depth-active draw filtering, temporal hysteresis, and a zero-stall GPU flat/UI-plane depth guard so 2D HUDs, score bars, and loading screens remain untouched.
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
- **GTK4**, **Libadwaita**, `gtk4-layer-shell`, **SDL 3.4+**, **Vulkan** headers/loader, **shaderc** (`glslc` + `spirv-val`, only needed if editing GLSL shaders), `pkg-config`, `cmake`, `ninja`, `clang`/`gcc`

<details>
<summary>Distribution package hints</summary>

- **Arch / CachyOS:** `git rustup cmake ninja clang pkgconf vulkan-headers vulkan-icd-loader shaderc spirv-tools gtk4 libadwaita gtk4-layer-shell sdl3`
- **Fedora:** `git cmake ninja-build clang pkgconf-pkg-config vulkan-headers vulkan-loader-devel glslc spirv-tools gtk4-devel libadwaita-devel gtk4-layer-shell-devel SDL3-devel`
- **Debian / Ubuntu (testing/sid with SDL 3.4+):** `git build-essential cmake ninja-build clang pkg-config libvulkan-dev glslc spirv-tools libgtk-4-dev libadwaita-1-dev libgtk4-layer-shell-dev libsdl3-dev`

</details>

### 1. Build `onca-engine` (Vulkan Runtime)

```sh
git clone -b rtx-ultra https://github.com/silverjagHQ/onca-engine.git ~/Projects/rosemary-fork
cd ~/Projects/rosemary-fork
cargo build --release --locked --package rosemary --bin rosemary
```

### 2. Build & Run `onca` (Launcher)

```sh
git clone -b rtx-ultra https://github.com/silverjagHQ/onca.git ~/Projects/Quadra
cd ~/Projects/Quadra
cargo build --release --workspace --locked
./target/release/quadra
```

Onca automatically detects the custom `~/Projects/rosemary-fork/target/release/rosemary` runtime by default (and still supports custom runner paths in Settings). Press **`Insert`** in-game to open the live tuning overlay.

---

## Configuration

All live graphics and latency settings are stored in `~/.config/onca/rtx_ultra.toml` and stay synchronized between the launcher Settings page and the in-game `Insert` overlay.

---

## Attribution & License

- **Onca Launcher** (`silverjagHQ/onca`) is licensed under the **MIT License** ([LICENSE](LICENSE)), forked from [QuadraHQ/Quadra](https://github.com/QuadraHQ/Quadra) (MIT).
- **Onca Engine** (`silverjagHQ/onca-engine`) is licensed under the **GNU General Public License v3.0 (GPL-3.0)**, forked from [QuadraHQ/rosemary-fork](https://github.com/QuadraHQ/rosemary-fork) and upstream [microlift/rosemary](https://github.com/microlift/rosemary) (GPL-3.0).
