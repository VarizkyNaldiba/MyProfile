#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustc >/dev/null 2>&1; then
  echo "Installing rustup (stable)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  export PATH="$HOME/.cargo/bin:$PATH"
fi

rustup target add wasm32-unknown-unknown

if ! trunk --version >/dev/null 2>&1; then
  case "$(uname -m)" in
    aarch64|arm64) TRUNK_TARGET="aarch64-unknown-linux-musl" ;;
    *) TRUNK_TARGET="x86_64-unknown-linux-musl" ;;
  esac
  echo "Installing trunk v0.22.2 (${TRUNK_TARGET})..."
  mkdir -p "$HOME/.cargo/bin"
  curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-${TRUNK_TARGET}.tar.gz" \
    | tar -xz -C "$HOME/.cargo/bin" trunk
  chmod +x "$HOME/.cargo/bin/trunk"
fi

trunk build --release
