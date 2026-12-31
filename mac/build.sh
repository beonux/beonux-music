#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Build Audio Player.app in target/mac, and before it, in .parts, all that it brings along.
set -euo pipefail
cd "$(dirname "$0")/.."
parts="$PWD/.parts"
mac/parts.py "$parts"
export PKG_CONFIG_LIBDIR="$parts/lib/pkgconfig:$parts/share/pkgconfig" MACOSX_DEPLOYMENT_TARGET=26.0
export RUSTFLAGS="-Clink-arg=-Wl,-headerpad_max_install_names"
cargo build --release --locked --workspace --bins
mac/bundle.py app "$parts" target/mac
