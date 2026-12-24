#!/bin/bash
# PixelQuest Studio on a Mac.
# The first time, this gets what is needed, builds the app and opens it.
# After that, just double-click "PixelQuest Studio.app".
# Run this file again to rebuild the app (for example after changing the engine).

cd "$(dirname "$0")" || exit 1
HERE="$(pwd)"
APP="$HERE/PixelQuest Studio.app"
RUST_VERSION="1.82.0"

say_step() { printf '\n\033[1;33m%s\033[0m\n' "$1"; }
stop() { printf '\n\033[1;31m%s\033[0m\n\n' "$1"; exit 1; }

[ "$(uname -s)" = "Darwin" ] || stop "This file is only for Macs."
[ -f "$HERE/engine/Cargo.toml" ] || stop "The \"engine\" folder is missing. Unzip the whole zip file and try again."
[ "$(sw_vers -productVersion | cut -d. -f1)" -ge 11 ] || stop "PixelQuest needs macOS 11 (Big Sur) or newer."

say_step "Step 1 of 3: Apple's developer tools"
have_tools() { xcode-select -p >/dev/null 2>&1 && xcrun --find clang >/dev/null 2>&1; }
if have_tools; then
  echo "Already here."
else
  echo "A window from Apple opens. Click Install there and wait until it says it is done."
  echo "This script goes on by itself after that."
  xcode-select --install >/dev/null 2>&1
  until have_tools; do sleep 5; done
  echo "Done."
fi

say_step "Step 2 of 3: Rust (the language the engine is written in)"
# Everything stays inside this folder. Nothing on your Mac is changed.
export RUSTUP_HOME="$HERE/.rust/rustup"
export CARGO_HOME="$HERE/.rust/cargo"
export RUSTUP_INIT_SKIP_PATH_CHECK=yes
CARGO="$CARGO_HOME/bin/cargo"
if [ -x "$CARGO" ] && "$CARGO" "+$RUST_VERSION" --version >/dev/null 2>&1; then
  echo "Already here."
else
  mkdir -p "$HERE/.rust"
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$HERE/.rust/rustup-init.sh" || stop "Could not download Rust. Check your internet connection and run this again."
  sh "$HERE/.rust/rustup-init.sh" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" || stop "Could not install Rust. Run this again. If it keeps failing, copy the text above and send it to Claude."
fi

say_step "Step 3 of 3: building PixelQuest (the first time takes a few minutes)"
export MACOSX_DEPLOYMENT_TARGET="11.0"
(cd "$HERE/engine" && "$CARGO" "+$RUST_VERSION" build --release --locked) || stop "The build did not finish. Copy the text above and send it to Claude."
mkdir -p "$HERE/projects"
"$HERE/engine/target/release/pixelquest" --make-app "$APP" || stop "Could not make the app. If PixelQuest is open, close it and run this again."

say_step "Ready!"
echo "From now on, double-click \"PixelQuest Studio\" in this folder:"
echo "  $HERE"
echo "Keep it next to the \"projects\" folder: your games are saved there."
echo
open "$APP"
