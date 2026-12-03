#!/bin/bash
set -euo pipefail

CWD="$(cd "$(dirname "$0")" && pwd)"
DEST="$CWD/.flatpak-build"
ROOT="$(realpath $CWD/../..)"

if [[ "$(basename $CWD /)" != "flatpak" || "$(basename $ROOT /)" != "WaifuFetcher" ]]; then
    echo "Wrong cwd: $CWD"
    exit 1
fi

rm -rf "$DEST"
mkdir -p "$DEST"


echo "Copying sources"
cp "$CWD/io.github.gicziunicorn.WaifuFetcher.yml" "$DEST/"
cp -a "$ROOT/src" "$DEST/"
cp -a "$ROOT/assets" "$DEST/"
cp "$ROOT/Cargo.toml" "$ROOT/Cargo.lock" "$ROOT/LICENSE" "$DEST/"

mkdir -p "$DEST/package"
cp "$CWD/io.github.gicziunicorn.WaifuFetcher.desktop" "$DEST/package/"


echo "Generating cargo-sources.json"
cd "$CWD/cargo-generator"
./venv/bin/python3 flatpak-cargo-generator.py $DEST/Cargo.lock -o $DEST/cargo-sources.json


read -r -p "Ready to build. Start? [Y/n] " input
if [[ -n "$input" && "${input,,}" != "y" && "$input" != "clean" ]];then
    echo "ok"
    exit 1
fi

cd "$DEST"
if [[ "$input" == "clean" ]]; then
    flatpak-builder --user \
      --force-clean \
      --install-deps-from=flathub \
      build-dir \
      ./io.github.gicziunicorn.WaifuFetcher.yml
else
    flatpak-builder --user \
      --install \
      --install-deps-from=flathub \
      build-dir \
      ./io.github.gicziunicorn.WaifuFetcher.yml
fi

echo "----------------------------"
echo "build done"


read -r -p "Make bundle? [Y/n] " input
if [[ -n "$input" && "${input,,}" != "y" ]];then
    echo "ok"
    exit 1
fi

cd "$CWD"
flatpak build-bundle \
  ~/.local/share/flatpak/repo \
  WaifuFetcher.flatpak \
  io.github.gicziunicorn.WaifuFetcher \
  master \
  --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo

echo "Generating checksum"
sha256sum "$CWD/WaifuFetcher.flatpak" > SHA256SUMS

echo "Bundle created"