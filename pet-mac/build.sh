#!/bin/bash
# Builds dist/Be-Bong.dmg for Apple and Intel chips. Needs a Mac with Xcode's command line tools, Rust and Python 3.
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=11.0
export RUSTFLAGS="--remap-path-prefix=$HOME=. --remap-path-prefix=$(cd .. && pwd)=."
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
rm -rf dist && app="dist/Be Bong.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources"
lipo -create -output "$app/MacOS/be-bong" target/{aarch64,x86_64}-apple-darwin/release/pet-mac
cp package/Info.plist "$app/"
cp package/be-bong.icns "$app/Resources/"
plutil -lint "$app/Info.plist"
codesign --force --sign - "dist/Be Bong.app"   # ad hoc: Apple chips refuse unsigned code
codesign --verify --strict "dist/Be Bong.app"
python3 -m venv target/venv && target/venv/bin/pip -q install dmgbuild==1.6.5
target/venv/bin/dmgbuild -s package/dmg.py "Be Bong" dist/Be-Bong.dmg
