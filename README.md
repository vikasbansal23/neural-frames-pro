<h1 align="center">Neural Frames Pro - AI Animation and Motion Render Studio for Windows 10/11</h1>

<p align="center"><i>Neural Frames Pro turns text prompts and still images into animated video clips, then refines motion, style and timing before export. This page documents the render engine, configuration paths, CLI flags and shortcuts used by animators, music video editors and motion designers running it on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3178c6?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Neural Frames Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vikasbansal23.github.io/neural-frames-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Neural Frames Pro is a Windows desktop renderer that combines prompt-driven frame generation with keyframe-level motion controls. It targets short-form animation, lyric and music video loops, and social clip export up to 4K.

### What It Does

The application generates a base frame sequence from a text prompt or a source image, then applies motion interpolation, style transfer passes and per-segment timing edits. The timeline preview updates at reduced resolution while the full-quality render runs in a background worker.

### Who It Is For

Motion designers, music video editors and content creators who need deterministic, re-renderable AI animation output rather than one-shot web generators. Projects are saved with their seed, sampler and style stack so a clip can be reproduced or diffed across machines.

### What Ships in the Build

The installer deploys the main GUI, the `nfpro-cli` headless renderer, the bundled motion model pack, a sample project set, and the FFmpeg exporter. GPU acceleration is enabled by default when a supported CUDA or DirectML device is present.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 6-core x64, AVX2 | 12-core x64, AVX-512 |
| RAM | 16 GB | 32 GB or more |
| GPU / display | DirectX 12 GPU, 6 GB VRAM | NVIDIA RTX 30-series or newer, 12 GB VRAM |
| Storage | 20 GB free SSD | 80 GB free NVMe SSD |
| Frame buffer | 512x512 preview, 2 GB scratch | 3840x2160 preview, 16 GB scratch |

## Key Features

* **Prompt-to-Sequence Render** , builds a full frame range from a prompt, seed and sampler preset in one pass.
* **Image Motion Transfer** , animates a still image using a motion profile sampled from a reference clip.
* **Timeline Segment Editor** , splits, retimes and reorders clip segments without re-rendering the whole project.
* **Style Stack** , layers up to four style adapters with per-adapter weight and blend curve.
* **Seed Lock and Diff** , pins a seed so two renders can be compared frame by frame.
* **Headless CLI Renderer** , runs full exports through `nfpro-cli` for scripting and batch queues.
* **Frame Interpolation** , inserts intermediate frames to raise 24 fps output to 48 or 60 fps.
* **Direct Export Presets** , encodes H.264, HEVC or ProRes through the bundled FFmpeg pipeline.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\NeuralFramesPro\config.toml` | Primary application settings and render defaults |
| `%LOCALAPPDATA%\NeuralFramesPro\cache\` | Preview frames and compiled model caches |
| `%APPDATA%\NeuralFramesPro\Roaming\projects\` | Recent project list and autosave snapshots |
| `%APPDATA%\NeuralFramesPro\Roaming\keys.json` | Keybind overrides and UI layout state |
| `%PROGRAMDATA%\NeuralFramesPro\models\` | Shared model packs installed for all users |
| `%PROGRAMDATA%\NeuralFramesPro\logs\` | Rotating render and scheduler logs |

| Setting | Default | Notes |
| --- | --- | --- |
| `render.backend` | `auto` | `auto`, `cuda`, `directml` or `cpu` |
| `render.preview_scale` | `0.5` | Preview resolution factor, 0.25 to 1.0 |
| `render.interpolation` | `off` | Enables frame insertion pass |
| `update.channel` | `stable` | `stable`, `beta` or `pinned` |
| `logging.level` | `info` | `error`, `warn`, `info`, `debug` |
| `telemetry.enabled` | `false` | Anonymous render metrics, opt-in only |
| `app.start_minimized` | `false` | Launch to system tray on login |

## Engine Comparison

| Backend | Device | Relative speed | VRAM use | When to pick |
| --- | --- | --- | --- | --- |
| CUDA | NVIDIA RTX | 1.0x (baseline) | High | Fastest full renders on RTX cards |
| DirectML | Any DX12 GPU | 0.6x | Medium | AMD, Intel Arc or mixed hardware |
| CPU | x64 AVX2 | 0.08x | Low | No GPU, or final verification passes |
| Hybrid | GPU + CPU | 0.9x | Medium | Large frame counts where VRAM is tight |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Start or pause render | `Ctrl+Enter` |
| Queue full-quality render | `Ctrl+Shift+Enter` |
| Split segment at playhead | `S` |
| Duplicate selected segment | `Ctrl+D` |
| Lock seed for comparison | `L` |
| Export current clip | `Ctrl+E` |
| Copy frame to clipboard | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--project` | path | Load a `.nfp` project file for headless render |
| `--prompt` | string | Generate from an inline text prompt |
| `--seed` | integer | Pin the sampler seed |
| `--backend` | `cuda`/`directml`/`cpu` | Force a render backend |
| `--fps` | integer | Output frame rate, 12 to 60 |
| `--interpolate` | `on`/`off` | Toggle the frame interpolation pass |
| `--out` | path | Output file or directory |
| `--log-level` | `error`..`debug` | Console and file log verbosity |

```bash
nfpro-cli --project "C:\Projects\loop.nfp" --backend cuda --fps 60 --interpolate on --out "C:\Exports\loop.mp4"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed successfully |
| `2` | Invalid arguments or missing project |
| `3` | GPU backend unavailable, fallback refused |
| `4` | Export or encode failure |
| `5` | Cancelled by user or scheduler |

## Troubleshooting

### Render stalls at 0 percent with a CUDA device

The worker initializes but never reports frame progress, usually after a driver update. Fix:

1. Confirm the driver version in NVIDIA Control Panel matches the CUDA runtime bundled with Neural Frames Pro.
2. Set `render.backend` to `directml` in `config.toml` and restart the application.
3. Clear `%LOCALAPPDATA%\NeuralFramesPro\cache\` to force model recompilation.
4. Re-run the CLI with `--log-level debug` and inspect `%PROGRAMDATA%\NeuralFramesPro\logs\`.
5. If it persists, switch the model pack to the CPU-verified variant to isolate the GPU path.

### Preview plays but full export produces black frames

The preview pipeline and export pipeline use separate encoder paths. Fix:

1. Check the output preset in the Export panel and switch from HEVC to H.264 to test.
2. Confirm the bundled FFmpeg binary under the install directory is not blocked by antivirus.
3. Set `render.interpolation` to `off` and re-export to rule out the insertion pass.
4. Export a single 2-second segment with the CLI to narrow the failing range.

### CLI returns exit code 3 on a laptop with switchable graphics

The renderer cannot pick a GPU when both integrated and discrete adapters enumerate. Fix:

1. Open Windows Settings, Graphics settings and set the `nfpro-cli.exe` preference to High performance.
2. Pass `--backend cuda` explicitly to bypass auto-detection.
3. Update the discrete GPU driver before retrying.
4. As a stopgap, use `--backend cpu` for verification renders only.

### Timeline scrubbing lags after a long session

Preview cache grows without eviction during extended editing. Fix:

1. Lower `render.preview_scale` to `0.25` and reload the project.
2. Close and reopen the project to flush the in-memory frame cache.
3. Manually clear `%LOCALAPPDATA%\NeuralFramesPro\cache\preview\`.
4. Restart the application to release the background worker memory.

## FAQ

### Can I reproduce a clip rendered on another machine?

Yes. Projects store the prompt, seed, sampler, style stack weights and backend identifier. Export the `.nfp` file with its model pack reference, and a matching install reproduces the sequence frame for frame.

### Does frame interpolation change the saved seed behavior?

Interpolation runs after the base sequence is generated, so the seed still governs the source frames. Inserted frames are derived deterministically from the configured interpolation model and do not consume new sampler seeds.

### Can the CLI run inside a scheduled task without a logged-in desktop?

`nfpro-cli` runs headless with no GUI dependency. Register it under Task Scheduler with the highest privileges, point `--project` at an absolute path and ensure the model pack is installed under `%PROGRAMDATA%` so the service account can read it.

## Notes

Neural Frames Pro is a Windows application; all product names, model pack names and export formats referenced here are acknowledged as trademarks of their respective owners. Behavior of GPU backends and encoder presets depends on the installed driver and bundled FFmpeg build version.