#!/usr/bin/env bash
# Start the game. Options are passed on, for example: ./play.sh --low
#
# A laptop with two graphics cards would use the slower one inside the processor. If
# there is an NVIDIA card, ask for that one instead. To use the built-in card, for a
# long battery or if the picture stays black: CARD=built-in ./play.sh
cd "$(dirname "$0")" || exit 1
if [ "${CARD:-fast}" != built-in ] && [ -e /proc/driver/nvidia/version ]; then
  export __NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia
fi
exec nix-shell --run "cargo run --release --offline -- $*"
