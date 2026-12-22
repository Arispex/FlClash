#!/usr/bin/env bash
# Packages a signed IPA into dist/: tool/package_ios.sh [development|ad-hoc|app-store]
set -euo pipefail
cd "$(dirname "$0")/.."

method=${1:-development}
case $method in
  development | ad-hoc | app-store) ;;
  *) echo "unknown export method: $method" >&2; exit 64 ;;
esac
if ! grep -qE '^APP_TEAM *= *[A-Z0-9]+' ios/Config/Local.xcconfig 2>/dev/null; then
  echo 'ios/Config/Local.xcconfig must set APP_BUNDLE_ID and APP_TEAM' >&2
  exit 1
fi

tool/build_ios_core.sh iphoneos
rm -rf build/ios/ipa
flutter build ipa --release --export-method "$method" --dart-define=APP_ENV="${APP_ENV:-pre}"

version=$(sed -n 's/^version: *\([^+]*\).*/\1/p' pubspec.yaml)
out=dist/FlClash-$version-ios-arm64.ipa
mkdir -p dist
cp build/ios/ipa/*.ipa "$out"
echo "$out"
