#!/bin/sh
# Build a standalone, locally signed macOS example.
set -eu
cd "$(dirname "$0")"
case "${1:-gallery}" in
    workbench) example=workbench; name=Workbench ;;
    workspaces) example=workspaces; name=Workspaces ;;
    gallery) example=gallery; name=Gallery ;;
    catalogue) example=catalogue; name=Catalogue ;;
    composition) example=composition; name=Composition ;;
    *) echo "Usage: sh package-macos.sh [workbench|workspaces|gallery|catalogue|composition]" >&2; exit 2 ;;
esac
cargo build --locked --release --example "$example"
app="target/Lightforest${name}.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "${CARGO_TARGET_DIR:-target}/release/examples/$example" "$app/Contents/MacOS/Lightforest${name}"
cp assets/Inter-LICENSE assets/Tabler-LICENSE "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>Lightforest${name}</string>
    <key>CFBundleIdentifier</key><string>com.lightforest.ui.$example</string>
    <key>CFBundleName</key><string>Lightforest $name</string>
    <key>CFBundleDisplayName</key><string>Lightforest $name</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
echo "Built $app"
