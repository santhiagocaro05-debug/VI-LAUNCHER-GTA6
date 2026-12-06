# Product

<!-- impeccable:product-schema 1 -->

## Platform

linux-desktop (native window built with egui/eframe 0.31, shipped as an AppImage; not web, iOS or Android)

## Users

Non-technical Linux players who own their own Xbox dump of the game and want to install and play it without touching a terminal, git or build scripts. They open the launcher, point it at the game folder, press one button to install, and from then on press one button to play.

## Product Purpose

VI LAUNCHER is the graphical installer and launcher for the official VIctory-xmem ports (AMD: lobomfz/VIctory-xmem, NVIDIA: CrumbleCode/VIctory-xmem-Nvidia). It detects the GPU and picks the backend, installs system dependencies, clones the official port, applies the launcher's own patches, builds it, prepares the shader/pipeline cache, launches the game, and keeps the port up to date. Success: first play in two clicks, every later play in one, and failures explained in plain language instead of build logs.

## Positioning

The repository does not contain the port; it wraps the official ports and hides the toolchain (Mesa/RADV, vkd3d, Wine prefix, `setup.sh`, `run.sh`). It chooses the right official port per GPU and only carries patches that are not upstream yet.

## Operating Context

- Long-running jobs: dependency install via pkexec/sudo + pacman, git clone, `setup.sh` build (~30 min, ~9 GB), cache preparation (~15–20 min), port updates.
- After the first game session the port may close the game to prepare pipelines; a separate always-on-top progress window shows that, even when the launcher is closed.
- Optional: the user's own copy of the external Z-ROX mod menu (not distributed).
- Saves live in `local/data/*/saves` inside the port directory.

## Capabilities and Constraints

- Screens: Inicio, Partidas, Mantenimiento, Registro, Ajustes, plus the standalone pipeline-progress window.
- Settings auto-save; each control has a single owner screen.
- UI languages: Spanish (key language) and English.
- Arch-based distros (pacman); AMD RDNA2+ and NVIDIA RTX tested; other AMD/NVIDIA cards allowed with a low-memory profile and visible warning; Intel unsupported.
- License GPL-3.0-or-later: every bundled asset (fonts, icons) must be redistributable. Söhne was requested but is commercial, so the free Geist family (OFL) is used instead.
- Undecided: saves export/import (phase 4 of the plan).

## Brand Commitments

- Name: "VI LAUNCHER"; the bundled game port is "VIctory-xmem".
- Credits the official ports and their authors.
- Never bundles or redistributes the game dump or Z-ROX.

## Evidence on Hand

No game artwork, screenshots or logos are bundled and none may be added unless they are redistributable. Icons: Remix Icon (`launcher/victory-launcher/assets/remixicon.ttf`).

## Product Principles

1. One obvious next action per screen; the player should never wonder what to press.
2. Hide the toolchain, never hide the truth: errors say what happened and what to do, with the log one click away.
3. Respect the machine: the launcher must stay light while the game and builds use the GPU, CPU and disk.
4. Safe by default: destructive or risky actions (reinstall, skipping patches, Z-ROX on AMD) are clearly marked and confirmed.
