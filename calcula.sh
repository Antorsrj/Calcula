#!/usr/bin/env bash
# Roda a Calcula a partir da árvore de fontes (debug).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export PATH="${HOME}/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:${PATH}"
cd "$ROOT"
exec cargo run --manifest-path "$ROOT/Cargo.toml" -- "$@"
