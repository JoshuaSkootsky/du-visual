# du-visual

A disk usage analyzer like `du` but with a TUI progress bar built with ratatui and crossterm.

[![Rust](https://img.shields.io/badge/rust-1.92%2B-blue.svg)](https://www.rust-lang.org)
[![Dependency Status](https://deps.rs/repo/github/anomalyco/opencode/status.svg)](https://deps.rs/repo/github/anomalyco/opencode)
[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg)](LICENSE)

## Installation

```bash
cargo install --path .
```

Or build from source:

```bash
git clone https://github.com/yourusername/du-visual.git
cd du-visual
cargo build --release
./target/release/du-visual
```

## Usage

```bash
# Scan current directory (default depth 10)
du-visual

# Scan specific path
du-visual /home/user/projects

# Adjust max depth
du-visual --max-depth 5 /var/log
```

## Controls

| Key | Action |
|-----|--------|
| `j` / `↓` | Move selection down |
| `k` / `↑` | Move selection up |
| `l` / `→` / `Enter` | Expand directory |
| `h` / `←` | Collapse directory |
| `g` | Go to top |
| `G` | Go to bottom |
| `q` / `Esc` | Quit |

## Features

- Real-time progress bar during scanning
- Navigate directory tree with keyboard
- Expand/collapse directories
- Human-readable size formatting (K, M, G, T)
- Configurable scan depth

## Requirements

- Rust 1.92 or later
- Terminal with mouse support (optional)