#!/usr/bin/env bash
set -euo pipefail
pnpm install --frozen-lockfile
pnpm --dir apps/app-frontend build
unset TAURI_CONFIG
cargo build --locked -p urod-launcher --release
