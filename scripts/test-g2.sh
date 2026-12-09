#!/usr/bin/env bash
# Local Linux proof. The Windows CI builds the same reader in MSYS2/UCRT64.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/prepare_font.py
cargo test --manifest-path src-tauri/Cargo.toml -p ig-annotation-writer --locked
cargo build --manifest-path src-tauri/Cargo.toml -p ig-annotation-writer --example g2 --bin ig-write --bin ig-pages --locked
npm ci --prefix tests/m2 --ignore-scripts --no-audit --no-fund
mkdir -p .cache/m2
c++ -std=c++20 tests/m2/g2/read.cpp $(pkg-config --cflags --libs poppler) -o .cache/m2/g2-read
pdftoppm -v
python3 -m unittest discover -s tests/m2/g2 -p 'test_*.py' -v
