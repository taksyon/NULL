#!/usr/bin/env bash
# Start the game. Options are passed on, for example: ./play.sh --low
cd "$(dirname "$0")" || exit 1
exec nix-shell --run "cargo run --release --offline -- $*"
