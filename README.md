<h1 align="center">Maxon Redshift 2026 - GPU Renderer for Windows 10/11</h1>

<p align="center"><i>Maxon Redshift 2026 is a GPU-accelerated biased renderer used by motion designers, VFX artists, and archviz generalists working in Cinema 4D, Maya, Blender, and Houdini. This page documents system requirements, configuration paths, render engine comparison, keyboard shortcuts, command-line flags, and troubleshooting for the Windows 10/11 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Maxon Redshift 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://shortwolfeast.github.io/maxon-redshift-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Maxon Redshift 2026 ships as a hybrid CPU/GPU renderer with a plugin bridge for each host DCC application, plus a standalone render node (`redshift-render.exe`) for headless batch work. Licensing uses Maxon App seat management with per-machine activation.

### What It Does

Renders photorealistic 3D scenes with GPU-accelerated ray tracing, biased global illumination, and a progressive IPR viewport. Supports RTX-accelerated denoising, out-of-core geometry via proxy files, and ACEScg color management.

### Who It Is For

Motion graphics artists needing fast iterations in Cinema 4D, VFX compositors pushing 4K frames through Redshift3D in Maya and Houdini, and product/lookdev artists in Blender who want biased-render speed with AOV compositing flexibility.

### What Ships in the Build

The installer bundles the host plugin binaries (`RS_Plugin` for C4D, Maya, Houdini, and Blender), the standalone CLI renderer, the Redshift3D licensing shim hooked into Maxon App, sample scenes, and proxy conversion utilities (`redshiftproxyconv.exe`).

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core x86-64 (SSE4.2) | 8-core Ryzen 7 / Core i7 or better |
| RAM | 16 GB | 64 GB (128 GB for out-of-core heavy scenes) |
| GPU | NVIDIA Pascal (GTX 1060 6GB), driver 536.xx | NVIDIA Ada (RTX 4070 or higher), 12 GB VRAM, driver 556.xx or newer |
| Display | 1920x1080 | 2560x1440, dual monitor for IPR |
| Storage | 5 GB free for install | 50 GB+ NVMe SSD for cache, proxies, and AOV output |

## Key Features

* **GPU Ray Tracing** , traces primary and secondary rays on CUDA cores with RTX hardware acceleration on Ada and Ampere GPUs.
* **Progressive IPR** , updates the render viewport in real time as you move lights, cameras, or material parameters.
* **Out-of-Core Geometry** , streams Redshift Proxy (`.rs`) files from disk when scene geometry exceeds VRAM.
* **AOV Compositing** , outputs arbitrary render passes (beauty, diffuse, specular, Z, cryptomatte) per layer.
* **RTX Denoising** , reduces sample counts by 4x to 8x using the OptiX denoiser, compatible with animated sequences.
* **Multi-Host Plugin Bridge** , exposes the same node graph inside Cinema 4D, Maya, Houdini, and Blender.
* **ACEScg Color Pipeline** , ships OCIO configs aligned with the ACES 1.3 reference so color matches Nuke and DaVinci.
* **Headless Render Node** , runs `redshift-render.exe` on machines without a DCC installed, absorbing Maxon App seats.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\Maxon\Redshift2026\` | Global render settings, license cache, and machine-level preferences |
| `%APPDATA%\Maxon\Redshift2026\` | Per-user config: UI layout, recent scenes, last-used engine |
| `%LOCALAPPDATA%\Maxon\Redshift2026\logs\` | Rolling log files (per host plugin, per render node) |
| `%LOCALAPPDATA%\Maxon\Redshift2026\cache\` | Shader compile cache, OptiX kernel cache, denoiser weights |
| `%PROGRAMDATA%\Maxon\Redshift2026\proxies\` | Default write location for `.rs` proxy conversions |
| `%USERPROFILE%\.maxon\redshift\` | User-scoped OCIO config and LUT overrides |

| Setting | Default | Notes |
|---|---|---|
| Compute Device | All CUDA devices | Restrict to a subset to free GPU for IPR while batch rendering |
| Unified Sampling | Enabled, 64 samples | Switch to Adaptive Sampling per-scene for faster IPR |
| Denoiser Mode | OptiX (RTX only) | Falls back to Altus if driver lacks OptiX runtime |
| Out-of-Core Enabled | Off | Turn on for scenes exceeding GPU VRAM; adds 10, 20% frame time |
| Update Channel | Stable | Options: Stable, Beta, Nightly (Nightly requires Maxon App enrollment) |
| Telemetry | Opt-in at install | Toggle in Maxon App Preferences, not the Redshift panel |
| Log Verbosity | Info | Set to Debug to diagnose plugin load failures per host |

## Engine Comparison

| Engine | Primary Backend | Hardware | Relative IPR Speed | Best For |
|---|---|---|---|---|
| Redshift (Biased) | CUDA + RTX | NVIDIA Pascal or newer | 1.0x (baseline) | Production motion design, tight iteration loops |
| Redshift (Brute Force GI) | CUDA + RTX | NVIDIA Pascal or newer | 0.4x | Final frames needing close-to-path-traced GI |
| Redshift (CPU Fallback) | SSE4.2 x86 | Any 4-core CPU | 0.15x | GPUs unavailable, or shader validation |
| Redshift Proxy Batch | CUDA + RTX | NVIDIA Pascal or newer | 2.5x (throughput) | Rendering pre-baked scenes across a farm |
| Redshift Denoised IPR | CUDA + RTX + OptiX | RTX 20-series or newer | 1.8x (perceived) | Previewing final-quality frames at 1/8 samples |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open Redshift RenderView | `Ctrl + R` |
| Toggle IPR on/off | `Ctrl + Shift + R` |
| Refresh shader cache | `Ctrl + Shift + F5` |
| Cycle GPU device set | `Ctrl + Alt + G` |
| Open Redshift Preferences panel | `Ctrl + ,` (within host app) |
| Toggle AOV overlay in RenderView | `Ctrl + Shift + A` |
| Lock camera in IPR | `Space` (in RenderView) |
| Copy IPR frame to clipboard | `Ctrl + Shift + C` (in RenderView) |
| Save current IPR frame as PNG | `Ctrl + S` (in RenderView) |
| Open log directory in Explorer | `Ctrl + Shift + L` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scene` | `path\to\file` | Load a `.rs` scene or native host file for headless rendering |
| `--output` | `dir_or_file` | Write rendered frame or sequence to path |
| `--frames` | `start-end` | Frame range as `1-240` or comma list `1,5,10` |
| `--engine` | `biased\|bf\|cpu` | Force render engine mode |
| `--device` | `0,1` | Restrict compute to specific CUDA device indices |
| `--samples` | `integer` | Override unified sample count for this run |
| `--denoise` | `optix\|altus\|off` | Set denoiser for the render pass |
| `--proxy-cache` | `dir` | Redirect out-of-core cache to a faster volume |

```
redshift-render.exe --scene "D:\shots\lookdev\hero_v012.rs" --frames 1-240 --output "D:\renders\hero\v012" --engine biased --device 0,1 --denoise optix
```

| Exit Code | Meaning |
|---|---|
| 0 | Render completed successfully |
| 1 | Invalid argument or missing scene file |
| 2 | No CUDA-capable device found or driver too old |
| 3 | License seat unavailable (Maxon App not signed in) |
| 4 | Out-of-memory during geometry or texture upload |

## Troubleshooting

### IPR renders black frames or shows only sky

Happens on Windows 11 22H2+ when the host plugin loads before the CUDA driver finishes initialization. Fix by delaying plugin load or forcing a device re-enumeration.
1. Open the host DCC (Cinema 4D, Maya, Houdini, Blender) and go to Redshift Preferences.
2. Under Compute Devices, click Refresh Devices. If no GPUs appear, close the host.
3. Set NVIDIA Control Panel > Manage 3D Settings > Preferred GPU to your discrete card.
4. Relaunch the host, then press `Ctrl + Shift + R` to re-arm IPR.

### "Redshift plugin failed to load" in Cinema 4D

Caused by a leftover `RS_Plugin` binary from an older Redshift release in the same `plugins` folder.
1. Navigate to `C:\Program Files\Maxon Cinema 4D\plugins\` and delete any `redshift*` folder.
2. Rerun the Maxon App installer for Redshift 2026 and confirm the C4D version matches.
3. Verify `%LOCALAPPDATA%\Maxon\Redshift2026\logs\c4d_plugin.log` for a version string mismatch.
4. Launch C4D as administrator once so the plugin can register its shader cache.

### Out-of-core proxy renders stall at 0% on NAS volumes

Out-of-core streaming requires random-read IOPS that SMB volumes often cannot sustain, appearing as a hang.
1. Open the scene in your host DCC and go to Redshift Settings > Out-of-Core.
2. Set Proxy Cache Path to a local NVMe volume, e.g. `D:\redshift-cache\`.
3. Confirm `%PROGRAMDATA%\Maxon\Redshift2026\proxies\` is not on a network share.
4. Re-run the render; expect a one-time 5, 15 minute cache warm-up on first use.

### Maxon App says "No license seats available" during batch render

Triggered when desktop and render-node instances share the same Maxon App account without seat pooling.
1. Open Maxon App > Settings > Licensing and confirm the machine is signed in.
2. Release an unused seat from Maxon App > Manage Seats on the primary workstation.
3. On the render node, run `redshift-render.exe --version` to force a license handshake.
4. If seats persist as locked, sign out on all machines, then sign back in one at a time.

## FAQ

### Does Redshift 2026 require an RTX GPU, or do GTX cards still work?

GTX (Pascal, Turing) and Ampere cards without RTX still render via CUDA; you lose OptiX denoising and RT-core acceleration on primary rays. Enable Altus denoising as a fallback in Redshift Preferences > Denoiser.

### Can I render Redshift scenes on a worker machine without a Maxon DCC installed?

Yes. `redshift-render.exe` accepts `.rs` proxy scenes and native host files, requires only a Maxon App seat and an NVIDIA driver, and does not need Cinema 4D, Maya, Houdini, or Blender installed.

### How does the 2026 shader cache differ from prior releases?

Redshift 2026 consolidates per-host shader caches into `%LOCALAPPDATA%\Maxon\Redshift2026\cache\` and invalidates them across host plugin updates. First render after an update takes 2, 4 minutes to recompile; subsequent renders reuse the shared cache.

## Notes

Maxon, Redshift, Cinema 4D, Maya, Houdini, and Blender are trademarks of their respective owners: Maxon Computer GmbH, Autodesk, Inc., SideFX, and the Blender Foundation. Refer to Maxon's official documentation and license agreements for current terms.