# COSMIC Calculator (`cosmic-calc`)

> [!WARNING]
> This app was developed with the assistance of an LLM

A lightweight, native Rust calculator for the **COSMIC** desktop environment using `libcosmic` and `wgpu`, packaged for easy installation with `cargo install` on **CachyOS** (and other Arch-based distributions).

## Features

- Native COSMIC theming (light/dark, accent colors, and spacing via `libcosmic`).
- Recursive-descent expression parser with operator precedence (`+`, `−`, `×`, `÷`, `%`, `^`, `√`, parentheses).
- Full keyboard support (`0-9`, `.`, `+`, `-`, `*`, `/`, `(`, `)`, `Enter`/`=`, `Backspace`, `Esc`).
- Built-in calculation history view (click any past entry to reuse its result).

## Prerequisites on CachyOS

Most COSMIC users already have Wayland and Vulkan/Mesa libraries installed. Ensure you have the Rust toolchain and build dependencies:

```bash
sudo pacman -S --needed base-devel rust libxkbcommon wayland
```

## Install with `cargo install`

Extract the archive, enter the project directory, and install directly to `~/.cargo/bin`:

```bash
unzip cosmic-calc.zip
cd cosmic-calc
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`, then launch from a terminal:

```bash
cosmic-calc
```

### Optional: Add to COSMIC App Launcher

```bash
install -Dm644 res/io.github.cosmic_calc.CosmicCalc.desktop ~/.local/share/applications/io.github.cosmic_calc.CosmicCalc.desktop
```

## Run Unit Tests

```bash
cargo test
```
