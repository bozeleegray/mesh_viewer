#!/usr/bin/env bash
# Build "Mesh Viewer.app": started from Finder or the Dock it has its icon and opens no Terminal window.
#   tools/make_macos_app.sh [FOLDER]      # default target/; for example /Applications
# The D&D catalog is not copied into it: the app finds dnd/catalog.sqlite in this checkout, or the file chosen in it.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
[[ "$(uname)" == Darwin ]] || { echo "this script needs macOS" >&2; exit 1; }
cargo build --release --manifest-path "$here/Cargo.toml"
target="${CARGO_TARGET_DIR:-$here/target}"
app="${1:-$target}/Mesh Viewer.app"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$target/release/mesh_viewer" "$app/Contents/MacOS/mesh_viewer"
cp "$here/assets/icon.icns" "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Mesh Viewer</string>
  <key>CFBundleDisplayName</key><string>Mesh Viewer</string>
  <key>CFBundleIdentifier</key><string>local.mesh-viewer</string>
  <key>CFBundleExecutable</key><string>mesh_viewer</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
touch "$app"   # Finder then reads the icon again
echo "$app"
