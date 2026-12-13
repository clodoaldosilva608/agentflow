#!/usr/bin/env bash
# Validação completa do AGENTFLOW (Fase 11 — homologação).
# Roda fmt, clippy, testes Rust, typecheck e build do frontend.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Rust: fmt =="
cargo fmt --all --check
echo "== Rust: clippy (-D warnings) =="
cargo clippy --workspace --all-targets -- -D warnings
echo "== Rust: testes =="
cargo test --workspace
echo "== Frontend: typecheck =="
npm run typecheck
echo "== Frontend: build desktop =="
npm run build:desktop
echo "== Validação concluída =="
