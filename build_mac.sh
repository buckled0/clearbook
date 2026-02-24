#!/usr/bin/env bash
# build_mac.sh — build Clearbook.app and Clearbook.dmg
set -e

echo "▶ Installing cargo-packager (if needed)..."
cargo install cargo-packager --locked 2>/dev/null || true

echo "▶ Generating icons from assets/icon.png..."
if [ -f "assets/icon.png" ]; then
  sips -z 16   16   assets/icon.png --out assets/icon_16x16.png         >/dev/null
  sips -z 32   32   assets/icon.png --out assets/icon_16x16@2x.png      >/dev/null
  sips -z 32   32   assets/icon.png --out assets/icon_32x32.png         >/dev/null
  sips -z 64   64   assets/icon.png --out assets/icon_32x32@2x.png      >/dev/null
  sips -z 128  128  assets/icon.png --out assets/icon_128x128.png       >/dev/null
  sips -z 256  256  assets/icon.png --out assets/icon_128x128@2x.png    >/dev/null
  sips -z 256  256  assets/icon.png --out assets/icon_256x256.png       >/dev/null
  sips -z 512  512  assets/icon.png --out assets/icon_256x256@2x.png    >/dev/null
  sips -z 512  512  assets/icon.png --out assets/icon_512x512.png       >/dev/null
  sips -z 1024 1024 assets/icon.png --out assets/icon_512x512@2x.png    >/dev/null
  echo "  Icons generated."
else
  echo "  ⚠ No assets/icon.png found."
  echo "    Add a 1024x1024 PNG at assets/icon.png and re-run."
  echo "    Continuing without a custom icon..."
fi

# cargo-packager runs `before-packaging-command` (cargo build --release)
# automatically, so we just need --release here to match the profile.
echo "▶ Packaging..."
cargo packager --release

echo ""
echo "✅ Done!"
echo "   App:  target/release/bundle/macos/Clearbook.app"
echo "   DMG:  target/release/bundle/macos/Clearbook.dmg"
echo ""
echo "Drag Clearbook.app to /Applications to install."
