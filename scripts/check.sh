#!/usr/bin/env bash
# CI 相当: fmt / clippy / cargo test / pytest。
# 事前に `.venv` 作成と `maturin develop --release` を済ませておくこと (docs/PROGRESS.md)。
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

if [ -x .venv/Scripts/python.exe ]; then PY=.venv/Scripts/python.exe; else PY=.venv/bin/python; fi

echo "== cargo fmt --check"; cargo fmt --all -- --check
echo "== cargo clippy";      cargo clippy --workspace --all-targets -- -D warnings
echo "== cargo test";        cargo test --workspace
echo "== pytest";            "$PY" -m pytest tests -q
echo "OK"
