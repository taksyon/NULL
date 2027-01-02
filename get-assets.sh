#!/usr/bin/env bash
# Fetch the models and textures. They are too big for git: 678 MB to download, 1685 MB on the
# disk. Once is enough. After an update of the game run it again: it looks first, and only
# downloads when something is missing or has changed.
#   ./get-assets.sh            fetch what is missing
#   ./get-assets.sh --check    only say what is missing or different
#
# Everything is made from free works. Who made them, and under which licence, stands in
# assets/licenses. A copy comes with the files.
set -euo pipefail
cd "$(dirname "$0")/assets"

# Written by dev/bundle: the archive that belongs to this version of the game.
release=playtest-12
sum=8d826881d43c8737420dc82328233962b580647f44b289d65f92822b40af0176
archive=null-assets-$release.tar.xz
from=https://github.com/taksyon/NULL/releases/download/$release/$archive

is() { [ "$(sha256sum < "$1")" = "$2  -" ]; }
# The names of all files in a folder that are missing or not what packed.sha256 says.
wrong() {
  while read -r right name; do
    [ -f "$1/$name" ] && is "$1/$name" "$right" || echo "$name"
  done < packed.sha256
}

missing=$(wrong packed)
if [ -z "$missing" ]; then echo "All models and textures are there."; exit; fi
if [ "${1:-}" = --check ]; then echo "Missing or different from $release:" $missing; exit 1; fi

# An archive that you have put into assets/ by hand is as good as a download, and stays.
file=$archive
if [ ! -f "$file" ]; then
  # When the line breaks, the part stays, and the next try goes on from there.
  file=$archive.part
  if ! { [ -f "$file" ] && is "$file" "$sum"; }; then
    echo "Downloading $archive"
    if command -v curl >/dev/null; then curl -fL --retry 3 -C - -o "$file" "$from"; else wget -c -O "$file" "$from"; fi
  fi
fi
if ! is "$file" "$sum"; then
  if [ "$file" = "$archive" ]; then echo "assets/$archive is damaged. Delete it and start once more."
  else rm "$file"; echo "The download was damaged. Please start once more."; fi
  exit 1
fi

echo "Unpacking"
new=$(mktemp -d ./unpacked.XXXXXX)
trap 'rm -rf "$new"' EXIT
tar -xJf "$file" -C "$new"
[ -z "$(wrong "$new/packed")" ] || { echo "The archive does not hold what packed.sha256 says."; exit 1; }
mkdir -p packed
for name in $missing; do
  # Nothing of yours is thrown away: what has to make room goes to assets/packed/before.
  if [ -e "packed/$name" ]; then mkdir -p packed/before; mv --backup=numbered "packed/$name" packed/before/; fi
  mv "$new/packed/$name" packed/
done
rm -rf packed/licenses
mv "$new/packed/licenses" packed/
rm -f "$archive.part"
echo "Done. ./play.sh starts the game."
[ ! -d packed/before ] || echo "What was there before is in assets/packed/before. Delete it if you do not need it."
