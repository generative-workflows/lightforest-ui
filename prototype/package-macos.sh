#!/bin/sh
# Build a standalone, locally signed macOS example.
set -eu
cd "$(dirname "$0")"
bundle=
case "${1:-gallery}" in
    workbench) example=workbench; name=Workbench ;;
    prototype|workspaces) example=workspaces; name=Prototype; bundle=prototype ;;
    gallery) example=gallery; name=Gallery ;;
    catalogue) example=catalogue; name=Catalogue ;;
    composition) example=composition; name=Composition ;;
    *) echo "Usage: sh package-macos.sh [prototype|workbench|workspaces|gallery|catalogue|composition]" >&2; exit 2 ;;
esac
cargo build --locked --release --example "$example"
app="target/Lightforest${name}.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>Lightforest${name}</string>
    <key>CFBundleIdentifier</key><string>com.lightforest.ui.${bundle:-$example}</string>
    <key>CFBundleName</key><string>Lightforest $name</string>
    <key>CFBundleDisplayName</key><string>Lightforest $name</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

install_example() {
    executable="$1/Contents/MacOS/Lightforest$2"
    # Replace the file without rewriting a running instance's executable.
    cp "${CARGO_TARGET_DIR:-target}/release/examples/$example" "$executable.new"
    mv -f "$executable.new" "$executable"
    cp assets/Inter-LICENSE assets/Tabler-LICENSE "$1/Contents/Resources/"
    codesign --force --sign - "$1"
    codesign --verify --strict "$1"
    echo "Built $1"
}

install_example "$app" "$name"

# Keep existing Workspaces launchers current without creating a second app on new installs.
workspaces="../target/LightforestWorkspaces.app"
if [ "$example" = workspaces ] && [ -d "$workspaces" ] &&
    [ "$(plutil -extract CFBundleIdentifier raw "$workspaces/Contents/Info.plist")" = com.lightforest.ui.workspaces ]; then
    install_example "$workspaces" Workspaces
fi
