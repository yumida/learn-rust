#!/usr/bin/env bash
set -euo pipefail
if [ $# -lt 1 ]; then
  echo "Usage: ./run_exercise.sh <langkah> [nama_file]"
  exit 1
fi
STEP="$1"
EX="${2:-main}"
RS="$STEP/exercises/$EX.rs"
if [ -f "$RS" ]; then
  rustc --edition 2021 -o /tmp/exer_"$STEP"_"$EX" "$RS" && /tmp/exer_"$STEP"_"$EX"
elif [ -f "$STEP/Cargo.toml" ]; then
  cargo run --manifest-path "$STEP/Cargo.toml"
else
  echo "Tidak menemukan $RS atau $STEP/Cargo.toml"
  exit 1
fi
