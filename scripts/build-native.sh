#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
platform=${1:-macos}
case "$platform" in
    macos)
        sdk=macosx
        target="$(uname -m)-apple-macosx14.0"
        app=build/macos/SaolaTodo.app
        executable="$app/Contents/MacOS/SaolaTodo"
        resources="$app/Contents/Resources"
        plist="$app/Contents/Info.plist"
        platform_name=MacOSX
        minimum_key=LSMinimumSystemVersion
        minimum_version=14.0
        ;;
    ios)
        sdk=iphonesimulator
        target="$(uname -m)-apple-ios17.0-simulator"
        app=build/ios/SaolaTodo.app
        executable="$app/SaolaTodo"
        resources="$app"
        plist="$app/Info.plist"
        platform_name=iPhoneSimulator
        minimum_key=MinimumOSVersion
        minimum_version=17.0
        ;;
    *)
        echo "Usage: $0 [macos|ios]" >&2
        exit 2
        ;;
esac

mkdir -p "$(dirname "$executable")" "$resources" build/module-cache
xcrun --sdk "$sdk" swiftc -sdk "$(xcrun --sdk "$sdk" --show-sdk-path)" \
    -target "$target" -module-cache-path "$PWD/build/module-cache" \
    -module-name SaolaTodo platforms/ios/TodoAPI.swift platforms/ios/TodoApp.swift -o "$executable"
cat > "$plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
<key>CFBundleIdentifier</key><string>org.saolabs.example.todo</string>
<key>CFBundleExecutable</key><string>SaolaTodo</string>
<key>CFBundleName</key><string>Saola Todo</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleSupportedPlatforms</key><array><string>$platform_name</string></array>
<key>$minimum_key</key><string>$minimum_version</string>
</dict></plist>
PLIST
codesign --force --sign - "$app"
echo "$app"
