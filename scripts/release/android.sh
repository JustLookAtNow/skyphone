#!/usr/bin/env bash
set -euo pipefail
umask 077
fail() { echo "$1" >&2; exit 1; }
cd "$(dirname "$0")/../.."
tools="${ANDROID_HOME:?}/build-tools/36.0.0"
version=$(python3 -c 'import json; print(json.load(open("app/package.json"))["version"])')
IFS=. read -r major minor patch <<< "$version"
code=$((major * 10000 + minor * 100 + patch))
sha=$(git rev-parse HEAD)
[[ ${GITHUB_SHA:-$sha} == "$sha" ]] || fail "Checkout differs from workflow commit"
apk="skyphone-v$version-android.apk"

case "${1:-}" in
  build)
    mkdir -p android/app/build/release-source
    printf '%s' "$sha" > android/app/build/release-source/skyphone-commit
    exec android/gradlew -p android -I "$PWD/scripts/release/version.gradle" \
      testDebugUnitTest testReleaseUnitTest assembleRelease ;;
  sign)
    [[ -z $(git status --porcelain --untracked-files=normal) ]] || { echo "Dirty checkout"; exit 1; }
    python3 -B scripts/release/android_login.py build
    [[ $sha == "$(git rev-parse HEAD)" && -z $(git status --porcelain) ]] || fail "Checkout changed"
    "$HOME/Library/Application Support/Skyphone/Signing/signer" sign \
      android/app/build/outputs/apk/release/app-release-unsigned.apk "$apk"
    ;;
  verify) apk=${SIGNED_APK:-$apk} ;;
  *) echo "Usage: $0 build|sign|verify" >&2; exit 2 ;;
esac

cert=$(cat scripts/release/android-cert.sha256)
source_sha=$(unzip -p "$apk" assets/skyphone-commit) || fail "Missing commit"
[[ $source_sha == "$sha" ]] || fail "APK commit mismatch"
[[ $cert =~ ^[a-f0-9]{64}$ ]] || fail "Invalid certificate pin"
report=$("$tools/apksigner" verify --verbose --print-certs "$apk")
grep -Fxq "Signer #1 certificate SHA-256 digest: $cert" <<< "$report"
grep -Fxq 'Number of signers: 1' <<< "$report"
grep -Fxq 'Verified using v3 scheme (APK Signature Scheme v3): true' <<< "$report" || fail "Missing APK v3 signature"
"$tools/zipalign" -c 4 "$apk" || fail "APK is not 4-byte zipaligned"
if grep -Ei 'certificate DN:.*CN=Android Debug' <<< "$report"; then exit 1; fi
info=$("$tools/aapt" dump badging "$apk")
grep -Fq "package: name='com.skyphone.overlay' versionCode='$code' versionName='$version' " <<< "$info" || fail "Package or version mismatch"
grep -Fxq "sdkVersion:'33'" <<< "$info" || fail "Unexpected minimum SDK"
grep -Fxq "targetSdkVersion:'36'" <<< "$info" || fail "Unexpected target SDK"
if grep -q '^application-debuggable' <<< "$info"; then exit 1; fi
python3 -B scripts/release/android_login.py verify "$apk"
shasum -a 256 "$apk"
