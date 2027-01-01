#!/usr/bin/env bash
# Build an unsigned M-Radr IPA for sideloading. Needs macOS and the iOS SDK.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

target="${IOS_TARGET:-aarch64-apple-ios}"
rustup target add "$target"
cargo build --release --locked --target "$target" --bin ytm-rs

app="$root/out/Payload/M-Radr.app"
rm -rf "$root/out/Payload" "$root/out/M-Radr-unsigned.ipa"
mkdir -p "$app"
cp "target/$target/release/ytm-rs" "$app/M-Radr"
cp ios/M-Radr/Info.plist "$app/Info.plist"
cp assets/icon/icon.png "$app/AppIcon.png"
# 120x120 is the iPhone home-screen size; keep the source if sips isn't here.
if command -v sips >/dev/null 2>&1; then
  sips -z 120 120 assets/icon/icon.png --out "$app/AppIcon.png" >/dev/null
  sips -z 180 180 assets/icon/icon.png --out "$app/AppIcon@3x.png" >/dev/null
fi
printf 'APPL????' > "$app/PkgInfo"

(cd "$root/out" && zip -qry M-Radr-unsigned.ipa Payload)
echo "IPA: $root/out/M-Radr-unsigned.ipa"
