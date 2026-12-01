# COSMIC Calculator (`cosmic-calc`)

> [!WARNING]
> This app was developed with the assistance of an LLM

A lightweight, native Rust calculator for the **COSMIC** desktop environment using `libcosmic` and `wgpu`, packaged for `cargo install` on **CachyOS** (and other Arch-based distributions).

## Features

- Native COSMIC theming (light/dark, accent colors, and spacing via `libcosmic`).
- Full keyboard support (`0-9`, `.`, `+`, `-`, `*`, `/`, `(`, `)`, `Enter`/`=`, `Backspace`, `Esc`).
- Built-in calculation history (bounded to 100 entries; click any past entry to reuse its result).

## Prerequisites on CachyOS

```bash
sudo pacman -S --needed base-devel rust libxkbcommon wayland
```

## Quick Install (`cargo install` + Desktop Shortcut)

```bash
unzip cosmic-calc.zip
cd cosmic-calc
./install.sh
```
