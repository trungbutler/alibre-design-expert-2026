<h1 align="center">Alibre Design Expert 2026 - Parametric CAD and Sheet Metal for Windows 10/11</h1>

<p align="center"><i>A mechanical design workstation for engineers, machinists, and product prototypers who need parametric 3D parts, assemblies, and manufacturable 2D drawings on a desktop. This page documents requirements, configuration paths, shortcuts, CLI flags, and fixes for the 2026 Expert build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Alibre Design Expert 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://trungbutler.github.io/alibre-design-expert-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Alibre Design Expert 2026 is a Windows desktop CAD application for parametric solid modeling, assembly creation, and drawing generation. It runs natively on Windows 10 and Windows 11 and stores all geometry as a feature history tree rather than static meshes.

### What It Does

Builds parts from sketches and features (extrude, revolve, sweep, loft, shell, fillet), assembles them with mate constraints, and produces associative 2D drawings and flat-pattern sheet metal parts sized for real manufacturing processes.

### Who It Is For

Mechanical engineers, tooling and fixture designers, small-shop machinists, and product prototypers who need a parametric kernel and manufacturable output without a full PLM suite attached.

### What Ships in the Build

The Expert tier includes part and assembly modeling, sheet metal with bend tables, the 2D drawing workspace, the Alibre Motion and Booleans add-ons, and a local file-based vault. Network license checkpoints and the offline activation flow are handled through the bundled Alibre License Utility.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core x64, 2.4 GHz | 8-core x64, 3.4 GHz or better |
| RAM | 8 GB | 32 GB (assemblies over 500 parts) |
| GPU / Display | DirectX 11, 1 GB VRAM, 1920x1080 | DirectX 12, 4 GB VRAM, 2560x1440 |
| Storage | 8 GB free on system drive | 50 GB NVMe SSD for parts, drawings, and rollback cache |
| Licensing | Local activation or network license manager | Network license manager with redundant checkpoint |

## Key Features

* **Parametric History Tree** , records every sketch and feature so dimensions and constraints can be edited after the fact without rebuilding geometry.
* **Assembly Mates** , constrains parts with coincident, concentric, angle, and motion mates and reports degrees of freedom per component.
* **Sheet Metal Workspace** , generates flanges, bends, and corner reliefs using configurable bend tables and exports flat patterns as DXF.
* **Associative 2D Drawings** , produces orthographic and sectioned views that update automatically when the source model changes.
* **STEP and IGES Interop** , imports and exports solid bodies and reads native history where the source format allows.
* **Alibre Motion** , drives assembly mates with motors and reports interference and travel envelopes over a time range.
* **Local Vault** , stores revisions and checkout state on disk without a server, with optional network vault for shared teams.
* **Design Booleans** , combines and subtracts bodies across parts in a single operation for mold and weldment workflows.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Alibre\Alibre Design\2026\` | User profile: workspace layout, toolbar customizations, recent file list |
| `%LOCALAPPDATA%\Alibre Design\2026\` | Local temp geometry cache, rollback files, and activation token |
| `%APPDATA%\Alibre\Alibre Design\2026\Keyboard\` | Exported and imported custom keyboard shortcut maps |
| `%PROGRAMDATA%\Alibre\License\` | Machine-wide license checkpoint and activation records |
| `%PROGRAMDATA%\Alibre\Alibre Design\2026\Templates\` | Shared part, assembly, drawing, and sheet metal templates |
| `%LOCALAPPDATA%\Alibre\Logs\` | Application, kernel, and license diagnostics output |

| Setting | Default | Notes |
|---------|---------|-------|
| Undo history depth | 50 steps | Raise to 200 on 32 GB machines; each step consumes memory per active document |
| Autosave interval | 10 minutes | Written to the local rollback folder; can be reduced to 2 minutes for heavy assemblies |
| Graphics mode | DirectX hardware | Fall back to software rendering when the GPU driver fails to init |
| Update channel | Stable | Switch to Beta only on non-production workstations |
| Log level | Info | Set to Debug when filing a support case; increases log size significantly |
| License type | Local node-lock | Switch to network checkpoint in the Alibre License Utility |
| Sheet metal bend table | ANSI default | Point at a shop-specific CSV under the shared templates folder |
| Recent files count | 10 | Adjustable from 5 to 40 in Options > General |

## Format Comparison

| Format | Type | Read | Write | File Size (typical part) | Best For |
|--------|------|------|-------|--------------------------|----------|
| Alibre Part (.AD_PRT) | Native parametric | Yes | Yes | 2 to 40 MB | Editing features and history |
| Alibre Assembly (.AD_ASM) | Native parametric | Yes | Yes | 5 MB to 1 GB | Mate-driven assemblies and motion |
| STEP (.step / .stp) | Neutral B-rep | Yes | Yes | 1 to 15 MB | Vendor handoff and CAM import |
| IGES (.igs / .iges) | Neutral surface | Yes | Yes | 2 to 30 MB | Legacy tools and surface data |
| DXF (.dxf) | 2D flat pattern | Yes | Yes | 100 KB to 5 MB | Laser, plasma, and waterjet cutting |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New part | Ctrl+N |
| Open file | Ctrl+O |
| Save | Ctrl+S |
| Save As | Ctrl+Shift+S |
| Start a 2D sketch | Ctrl+Shift+K |
| Extrude selected sketch | E |
| Revolve selected sketch | R |
| Insert component into assembly | Ctrl+Insert |
| Apply coincident mate | M |
| Regenerate model | Ctrl+Alt+R |
| Fit view to screen | Ctrl+Shift+F |
| Export STEP | Ctrl+Shift+E |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-open` | `<path>` | Launches the application with the specified part, assembly, or drawing loaded |
| `-batch` | `<script.adp>` | Runs a recorded macro script headless and exits |
| `-convert` | `<in> <out>` | Converts a supported file to STEP, IGES, or DXF without opening the UI |
| `-license` | `local` or `network` | Forces the licensing mode for the session |
| `-loglevel` | `info`, `warn`, `debug` | Sets the session log verbosity override |
| `-safe` | none | Starts in safe mode with add-ons disabled and default workspace |
| `-norecent` | none | Skips loading the recent file list, useful on shared workstations |
| `-profile` | `<name>` | Loads the named user profile instead of the default |

```bash
AlibreDesign.exe -convert ./fixtures/bracket.AD_PRT ./export/bracket.step -loglevel info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Invalid argument or unsupported file format |
| 2 | License checkout failed |
| 3 | File locked or read-only destination |
| 4 | Kernel or geometry error during conversion |

## Troubleshooting

### Application fails to launch after a Windows update

Startup hangs or exits silently right after a cumulative update installs. This is usually a broken DirectX or graphics driver init path.

1. Launch with the `-safe` flag to bypass add-ons and default workspace.
2. Open Options > Display and switch graphics mode to software rendering.
3. Update the GPU driver to the vendor's studio or enterprise branch, not the gaming branch.
4. Reboot and relaunch normally, then re-enable hardware acceleration one step at a time.

### Missing license after switching networks

The application opens in viewer mode and reports a checkpoint failure on a machine that worked yesterday.

1. Open the Alibre License Utility from the Start menu.
2. Confirm the checkpoint host name and port match the license manager record.
3. Use the Release License action to return the seat, then Check Out again.
4. If the machine was imaged or cloned, regenerate the hardware fingerprint under the Activation tab.

### Sheet metal flat pattern is empty or wrong size

The flat pattern view comes out blank, or bend deductions do not match the shop output.

1. Verify the bend table assigned to the part matches the material and thickness.
2. Check that all bends are inside the sheet metal workspace, not modeled as solid fillets.
3. Recompute the part with Ctrl+Alt+R and confirm no feature is suppressed.
4. Export the flat pattern as DXF and confirm units are millimeters or inches as intended.

### Assembly mates fail to solve

Components jump to unexpected positions or the mate manager reports an over-constrained assembly.

1. Open the Mate Manager and check the degrees-of-freedom readout per component.
2. Remove any redundant coincident and concentric pairs on the same faces.
3. Confirm the affected components are not fixed, or release the fix temporarily.
4. Reapply mates in the order of dependency, base part first, then subassemblies.

## FAQ

### Can Alibre Design Expert 2026 open files saved by older Alibre versions?

Yes. Native `.AD_PRT`, `.AD_ASM`, and `.AD_DRW` files from prior releases open and upgrade in place, but the saved file is rewritten to the 2026 schema, so keep a backup if the file must remain readable by an older seat.

### How does the local vault differ from a network vault for team collaboration?

The local vault stores revisions and checkout state on the workstation's disk with no server involved, which suits single-user work. The network vault points at a shared folder or server path and coordinates checkout across multiple seats, and it is required if two people must edit the same assembly.

### What is the practical part count limit for a single assembly session?

The parametric kernel handles several thousand bodies, but interactive performance depends heavily on RAM and feature count rather than raw part count. On a 32 GB workstation with 8 GB+ VRAM, assemblies in the 1,000 to 1,500 part range with moderate feature trees remain responsive; above that, use subassemblies and lightweight configurations.

## Notes

Alibre Design is a trademark of Alibre, LLC. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Product names and formats referenced here belong to their respective owners; this page documents the 2026 Expert build as shipped.