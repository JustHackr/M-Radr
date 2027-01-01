#!/usr/bin/env bash
# Build a runnable M-Radr APK (debug-signed release) for sideloading.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

: "${ANDROID_HOME:=${ANDROID_SDK_ROOT:-$HOME/android-sdk}}"
: "${ANDROID_NDK_HOME:=${NDK_HOME:-$ANDROID_HOME/ndk/27.2.12479018}}"
export ANDROID_HOME ANDROID_NDK_HOME ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"

if ! command -v cargo-ndk >/dev/null 2>&1; then
  cargo install cargo-ndk --locked
fi

mkdir -p android/app/src/main/jniLibs
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 --platform 26 \
  -o android/app/src/main/jniLibs \
  build --release --locked --lib

# Icons from the desktop PNG, if the mipmaps are missing.
if [[ ! -f android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png ]]; then
  bash "$root/scripts/make-android-icons.sh"
fi

cd android
if [[ ! -x ./gradlew ]]; then
  gradle wrapper --gradle-version 8.11.1
fi
./gradlew --no-daemon assembleRelease
mkdir -p "$root/out"
cp app/build/outputs/apk/release/app-release.apk "$root/out/M-Radr.apk"
echo "APK: $root/out/M-Radr.apk"
