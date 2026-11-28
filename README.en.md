<div align="center">
  <img src="./assets/gitmach-logo.svg" alt="GitMach Logo" width="76" height="76" />
  <h1>GitMach</h1>
  <p>A High-Performance Git Desktop Client Built for Large Repositories and High-Density Workflows</p>
  <p>
    <a href="./README.md">简体中文</a>
    &nbsp;|&nbsp;
    <strong>English</strong>
    &nbsp;|&nbsp;
    <a href="https://spacenemo.github.io/git-mach/?lang=en">Interactive Showcase</a>
    &nbsp;|&nbsp;
    <a href="https://github.com/SpaceNemo/git-mach/releases">Releases</a>
  </p>
  <p>
    <a href="./LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="License: GPL v3" /></a>
    <img src="https://img.shields.io/badge/Tauri-2.0-amber.svg" alt="Tauri 2.0" />
    <img src="https://img.shields.io/badge/Rust-Native%20Engine-orange.svg" alt="Rust" />
    <img src="https://img.shields.io/badge/Vue-3-42b883.svg" alt="Vue 3" />
  </p>
</div>

---

## Overview

**GitMach** is a high-performance desktop Git client powered by **Tauri 2.0** and **Rust**. Designed for real-world scale, it tackles slow repository status scans, UI freezes on oversized diffs, out-of-order multi-commit cherry-picks, and complex merge conflicts. By pairing a native Rust backend with Vue 3 virtual scrolling and Web Worker diff parsing, GitMach stays responsive across large commit histories while maintaining a compact installer footprint.

> Visit the [**GitMach Interactive Showcase**](https://spacenemo.github.io/git-mach/?lang=en) ([local preview](./docs/index.html)) to explore the commit topology graph, split diff viewer, batch cherry-pick pre-flight pipeline, and all six built-in themes directly in your browser.

---

## Key Features

### 1. High-Efficiency Workspace & Reliable Commits
- **Multi-Select & Granular Staging**: Supports `Ctrl+Click` and `Ctrl+A` multi-selection to stage, unstage, or discard files in bulk, alongside individual hunk staging/reverting, quick `.gitignore` rule appending, and Reveal in Explorer.
- **Changelists & Unified Composer**: Organize modified files into custom Changelists for grouped commits. Features a single-input commit composer, a **Bypass Commit Hooks (`--no-verify`)** option, a live commit progress indicator, and copyable Git error modals.

### 2. Large-File Memory Mapping & Binary Guard
- **Threshold Interception**: Automatically intercepts oversized text files and binary assets before they stall the editor.
- **64 KB Sliding Window Preview**: Streams arbitrary byte offsets on demand via `memmap2`, with zero-copy image rendering and logical binary edit locks to prevent accidental overwrites.

### 3. Web Worker Async Diff Engine
- **Unified & Split Diff Views**: Offloads diff parsing and word-level inline highlighting to a dedicated Web Worker, supporting both Unified and side-by-side Split views.

### 4. Commit Graph & Branch Filtering
- **Adaptive Continuous Topology Graph**: Streams history in 150-commit sliding pages with adaptive lane spacing so parallel branch lines remain clean without overlapping commit summaries. Supports filtering by all branches, current `HEAD` branch, or a specific branch, plus click-to-locate navigation from the sidebar.
- **Instant Branch Search**: Built-in sidebar search bar filters both local and remote branches in real time.
- **Comprehensive Context Menu**: Create branches/tags/patches, Revert, Reset, Checkout, Amend/Reword, Cherry-pick, Merge, Rebase, copy SHA or commit details, and compare revisions.

### 5. Topological Batch Cherry-Pick
- Select multiple non-contiguous commits via `Ctrl`, `Shift`, or marquee drag. GitMach computes an **ancestor-first topological order**, warns about missing gaps, validates `patch-id` digests to detect upstream duplicates, pauses safely on conflicts, and supports resume or one-click batch rollback.

### 6. Advanced Git Workflows & Session Persistence
- **Interactive Rebase & Three-Way Conflict Desk**: Visual `pick`, `reword`, `squash`, `fixup`, and `drop` editing with reordering; resolve conflicted files via context menu actions (Ours / Theirs / Mark Resolved / Mark Unresolved) or the three-way merge desk.
- **Repository Hub & Session Restore**: Supports Clone (including shallow clone and sparse checkout), Add existing repo, and Create new repo. Remembers your open repository tabs and last active repository across launches, and provides a custom context menu (Open, Reveal in Explorer, Pin, Rename, Remove) on recent repository entries.
- **Additional Views**: Stash manager, Reflog browser with safe rollback, Submodule & Git LFS management, and remote name/URL editing.

---

## Built-In Themes

GitMach ships with 6 calibrated light and dark themes and optional OS appearance synchronization:

| Theme | Mode | Palette |
| :--- | :---: | :--- |
| **Obsidian Mach** | Dark | Aviation charcoal with signal amber (Default) |
| **Daylight Studio** | Light | Crisp studio paper with cobalt blue |
| **Abyssal Teal** | Dark | Deep slate with radar teal |
| **Warm Parchment** | Light | Eye-care parchment with terracotta |
| **Nordic Slate** | Dark | Cool slate with glacier cyan |
| **Emerald Carbon** | Dark | Dark carbon with emerald green |

---

## Tech Stack

- **Desktop Shell**: Tauri 2.0
- **Backend & Git Engine**: Rust, git2 (libgit2), Git CLI, Tokio, Rayon, memmap2, notify, serde, thiserror, encoding_rs
- **Frontend**: Vue 3, TypeScript, Pinia, Vite
- **UI & Performance**: Tailwind CSS v4, lucide-vue-next, @tanstack/vue-virtual, Web Worker
- **Icons & Packaging**: pnpm, @resvg/resvg-js, NSIS (Windows Installer)

---

## Commands

### Prerequisites

- Node.js
- pnpm
- Rust (`rustc` / `cargo`)
- Git (available in system `PATH`)

### Install Dependencies

```bash
pnpm install
```

### Development

```bash
# Start full Tauri desktop app with hot reload
pnpm tauri dev

# Start Vite frontend dev server only
pnpm dev
```

### Build & Test

```bash
# Type-check and build production frontend bundle
pnpm build

# Run Rust backend unit tests
cd src-tauri && cargo test
```

### Icons & Release Packaging

```bash
# Regenerate application, installer, and uninstaller icons from assets/gitmach-logo.svg
pnpm gen:icons

# Build release binary and Windows NSIS installer
pnpm tauri build
```

Output installer path: `src-tauri/target/release/bundle/nsis/GitMach_1.0.0_x64-setup.exe`

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` | Open global Command Palette |
| `Ctrl + 1` | Switch to Workspace & Commit view |
| `Ctrl + 2` | Switch to Commit History & Graph view |
| `Ctrl + Enter` | Commit changes (when commit input is focused) |
| `Ctrl + ,` | Open Settings |
| `F5` | Refresh current repository status |

---

## License & Copyright

GitMach is open-sourced under the **GNU General Public License v3.0 (GPL-3.0)**. See [LICENSE](./LICENSE) for the full license text.

- **Copyright**: `Copyright (C) 2026 caolulu`
- **Author**: [SpaceNemo](https://github.com/SpaceNemo) (`caoluluu@163.com`)

Under the GPL-3.0 license, you are free to use, copy, modify, and distribute this software. Any modified version you distribute must also be licensed under GPL-3.0 and preserve the original copyright notice.
