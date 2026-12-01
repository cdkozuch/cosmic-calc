#!/usr/bin/env bash
set -euo pipefail

cargo test
cargo install --path .

DESKTOP_DST="${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.cosmic_calc.CosmicCalc.desktop"
install -Dm644 res/io.github.cosmic_calc.CosmicCalc.desktop "$DESKTOP_DST"
sed -i "s|^Exec=cosmic-calc|Exec=$HOME/.cargo/bin/cosmic-calc|" "$DESKTOP_DST"

echo "Installed cosmic-calc to $HOME/.cargo/bin/cosmic-calc"
echo "Installed desktop entry to $DESKTOP_DST"
