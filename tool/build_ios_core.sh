#!/usr/bin/env bash
# Builds the Core the iOS app and its packet tunnel link: tool/build_ios_core.sh [iphoneos|iphonesimulator]
set -euo pipefail
cd "$(dirname "$0")/.."

platform=${1:-iphoneos}
case $platform in
  iphoneos) target=aarch64-apple-ios ;;
  iphonesimulator) target=aarch64-apple-ios-sim ;;
  *) echo "unknown platform: $platform" >&2; exit 64 ;;
esac

# iOS lends the Core no system roots, so the release's pinned bundle goes in; the repository's copy is empty.
bundle=concord/assets/ca-certificates.crt
if [ ! -s "$bundle" ]; then
  pin() { sed -n "s/^ *$1: *//p" .github/workflows/build.yaml | head -n 1; }
  name=$(pin CA_BUNDLE)
  cached=build/concord/$name
  mkdir -p build/concord
  [ -s "$cached" ] || curl -fsSL --retry 3 -o "$cached" "https://curl.se/ca/$name"
  if ! echo "$(pin CA_BUNDLE_SHA256)  $cached" | shasum -a 256 -c -; then
    rm -f "$cached"
    exit 1
  fi
  trap ': > "$bundle"' EXIT
  cp "$cached" "$bundle"
fi

export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/concord/target}
export IPHONEOS_DEPLOYMENT_TARGET=16.0
# The MITM certificate the user installs carries it.
export CONCORD_PRODUCT_NAME=SwiftFlClash

# No local path lands in the binary; of the prefixes that match, the last one wins.
rust_flags=()
c_flags=()
for map in "$HOME=~" "$PWD=." "$CARGO_TARGET_DIR=/target" "${CARGO_HOME:-$HOME/.cargo}=/cargo"; do
  rust_flags+=("--remap-path-prefix=$map")
  c_flags+=("-ffile-prefix-map=$map")
done
export CARGO_ENCODED_RUSTFLAGS
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f'; echo "${rust_flags[*]}")
export "CFLAGS_${target//-/_}=${c_flags[*]}" "CXXFLAGS_${target//-/_}=${c_flags[*]}"

manifest=build/concord/app
python3 tool/ios_core_manifest.py "$manifest"
# From concord/, whose toolchain file and cargo configuration apply to the directory cargo runs in.
(cd concord && cargo build --release --target "$target" --manifest-path "../$manifest/Cargo.toml")

out=build/concord/$platform
mkdir -p "$out"
cp "$CARGO_TARGET_DIR/$target/release/libconcord_ios.a" "$out/"
echo "$out/libconcord_ios.a"
