#!/usr/bin/env bash
# 打包 macOS .dmg 安装镜像（含 TimeReminder.app 与 /Applications 快捷方式）
# 用法：bash scripts/dmg.sh
# 产物：target/release/TimeReminder-<version>-macos-<arch>.dmg
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_NAME="TimeReminder"
VOL_NAME="TimeReminder"
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p;}' Cargo.toml | head -n1)"
VERSION="${VERSION:-0.1.0}"
ARCH="$(uname -m)"

bash "$ROOT/scripts/bundle.sh"

APP_DIR="$ROOT/target/release/$APP_NAME.app"
STAGING="$ROOT/target/release/dmg-staging"
DMG_PATH="$ROOT/target/release/${APP_NAME}-${VERSION}-macos-${ARCH}.dmg"

echo "==> 准备 DMG 镜像内容"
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
