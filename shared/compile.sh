#!/usr/bin/env bash
set -euo pipefail
if [ $# -lt 1 ]; then
  echo "Usage: ./compile.sh <langkah>"
  exit 1
fi
cargo build --manifest-path "$1/Cargo.toml"
