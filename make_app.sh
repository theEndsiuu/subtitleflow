#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
swiftc -O -parse-as-library -target arm64-apple-macos11.0 gui/SubtitleFlow.swift -o target/release/gui
APP=dist/SubtitleFlow.app/Contents
rm -rf dist/SubtitleFlow.app
mkdir -p "$APP/MacOS" "$APP/Resources"
cp target/release/gui target/release/subtitleflow ../tinyasr-cli/target/release/tinyasr-cli ../ffmpeg-9.0.2/ffmpeg "$APP/MacOS/"
cp THIRD_PARTY.md "$APP/Resources/"
cp uz.tzf LICENSE "$APP/Resources/"
cp ../ffmpeg-9.0.2/COPYING.LGPLv2.1 "$APP/Resources/FFmpeg-LICENSE.txt"
cat > "$APP/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>SubtitleFlow</string>
<key>CFBundleIdentifier</key><string>com.theendsiuu.subtitleflow</string>
<key>CFBundleExecutable</key><string>gui</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.2</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --deep -s - dist/SubtitleFlow.app
echo "APP tayyor"
