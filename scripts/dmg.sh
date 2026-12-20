#!/usr/bin/env bash
# 打包 macOS .dmg 安装镜像（含 TimeReminder.app 与 /Applications 快捷方式）
# 用法：
#   bash scripts/dmg.sh                       # 当前本机架构
#   bash scripts/dmg.sh aarch64-apple-darwin  # Apple Silicon (arm64)
#   bash scripts/dmg.sh x86_64-apple-darwin   # Intel (x86_64)
# 产物：target/release/TimeReminder-<version>-macos-<arch>.dmg
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_NAME="TimeReminder"
VOL_NAME="TimeReminder"
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p;}' Cargo.toml | head -n1)"
VERSION="${VERSION:-0.1.0}"
TARGET="${1:-}"

if [ -n "$TARGET" ]; then
    bash "$ROOT/scripts/bundle.sh" "$TARGET"
    APP_DIR="$ROOT/target/$TARGET/release/$APP_NAME.app"
    case "$TARGET" in
        aarch64-apple-darwin) ARCH="arm64" ;;
        x86_64-apple-darwin) ARCH="x86_64" ;;
        *) ARCH="$TARGET" ;;
    esac
else
    bash "$ROOT/scripts/bundle.sh"
    APP_DIR="$ROOT/target/release/$APP_NAME.app"
    ARCH="$(uname -m)"
fi

mkdir -p "$ROOT/target/release"
STAGING="$ROOT/target/release/dmg-staging-$ARCH"
DMG_PATH="$ROOT/target/release/${APP_NAME}-${VERSION}-macos-${ARCH}.dmg"

echo "==> 准备 DMG 镜像内容 ($ARCH)"
rm -rf "$STAGING" "$DMG_PATH"
mkdir -p "$STAGING"
cp -R "$APP_DIR" "$STAGING/"
ln -s /Applications "$STAGING/Applications"

echo "==> 生成 $DMG_PATH"
hdiutil create \
    -volname "$VOL_NAME" \
    -srcfolder "$STAGING" \
    -ov \
    -format UDZO \
    "$DMG_PATH"

rm -rf "$STAGING"

echo "==> SHA-256:"
shasum -a 256 "$DMG_PATH"
echo "==> 完成：$DMG_PATH"
