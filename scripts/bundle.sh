#!/usr/bin/env bash
# 构建 release 二进制并打包成 macOS .app（菜单栏应用，不显示 Dock 图标，不弹终端）
# 用法：
#   bash scripts/bundle.sh                       # 构建当前本机架构
#   bash scripts/bundle.sh aarch64-apple-darwin  # 指定 Apple Silicon
#   bash scripts/bundle.sh x86_64-apple-darwin   # 指定 Intel
# 产物：target/release/TimeReminder.app（指定 target 时位于 target/<target>/release/TimeReminder.app）
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_NAME="TimeReminder"
DISPLAY_NAME="起来活动一下"
BIN_NAME="time-reminder"
BUNDLE_ID="dev.local.time-reminder"
MIN_MACOS="11.0"
TARGET="${1:-}"

# 从 workspace Cargo.toml 读取版本号
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p;}' Cargo.toml | head -n1)"
VERSION="${VERSION:-0.1.0}"

if [ -n "$TARGET" ]; then
    echo "==> cargo build --release --target $TARGET"
    cargo build --release --target "$TARGET" -p "$BIN_NAME"
    OUT_DIR="$ROOT/target/$TARGET/release"
else
    echo "==> cargo build --release"
    cargo build --release -p "$BIN_NAME"
    OUT_DIR="$ROOT/target/release"
fi

APP_DIR="$OUT_DIR/$APP_NAME.app"
CONTENTS="$APP_DIR/Contents"

echo "==> 生成 $APP_DIR"
rm -rf "$APP_DIR"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources"

cp "$OUT_DIR/$BIN_NAME" "$CONTENTS/MacOS/$BIN_NAME"
chmod +x "$CONTENTS/MacOS/$BIN_NAME"

if [ -f "$ROOT/assets/AppIcon.icns" ]; then
    cp "$ROOT/assets/AppIcon.icns" "$CONTENTS/Resources/AppIcon.icns"
fi

cat > "$CONTENTS/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>zh_CN</string>
    <key>CFBundleExecutable</key>
    <string>$BIN_NAME</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_ID</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>
    <string>$DISPLAY_NAME</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>LSMinimumSystemVersion</key>
    <string>$MIN_MACOS</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

plutil -lint "$CONTENTS/Info.plist" >/dev/null

# ad-hoc 签名（本机自用即可；失败不影响使用）
if command -v codesign >/dev/null 2>&1; then
    echo "==> ad-hoc 签名"
    codesign --force --deep -s - "$APP_DIR" || echo "警告：codesign 失败，可忽略"
fi

echo "==> 完成：$APP_DIR"
echo "    运行：open \"$APP_DIR\""
echo "    安装：cp -R \"$APP_DIR\" /Applications/"
