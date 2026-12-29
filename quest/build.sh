#!/bin/bash
# Packs and signs the Quest app. Usage: quest/build.sh <engine> <key.jks> <password file> <out.apk>
# The engine is the same app built for the headset: cargo build --release --features quest --target aarch64-unknown-linux-musl
# Needs the Android SDK, and from Ubuntu: aapt apksigner zipalign dalvik-exchange libandroid-23-java openjdk-8-jdk-headless
set -eo pipefail
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
engine=$(realpath "$1"); key=$(realpath "$2"); pass=$(realpath "$3"); out=$(realpath -m "$4")
cd "$(dirname "$0")"
kit=/usr/lib/android-sdk/platforms/android-23/android.jar; jdk=/usr/lib/jvm/java-8-openjdk-amd64/bin
# The size of the window is newer than Ubuntu's kit, so the packing uses Android's own tools, and both have to be of the same version.
sdk=${ANDROID_HOME:-/usr/lib/android-sdk}; aapt=; for n in 36 35 34 33 32 31 30; do t=$(ls -d "$sdk/build-tools/$n".* 2>/dev/null | grep -v -- -rc | tail -n 1 || true); if [ -n "$t" ] && [ -x "$t/aapt" ] && [ -f "$sdk/platforms/android-$n/android.jar" ]; then aapt=$t/aapt; new=$sdk/platforms/android-$n/android.jar; break; fi; done
test -n "$aapt" || { echo "No Android SDK with aapt found in $sdk"; exit 1; }; echo "Packing with $aapt"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' ../Cargo.toml | head -n 1)
# A headset only accepts an update with a higher number: 1.2.3 becomes 10203.
IFS=. read -r a b c <<< "$version"; code=$((a * 10000 + b * 100 + c))
w=$(mktemp -d)
mkdir -p "$w/gen" "$w/cls" "$w/apk/lib/arm64-v8a" "$w/assets"
cp -r ../ui "$w/assets/ui"
mkdir "$w/assets/ui/peakpic"; for x in ../assets/peak/*.png; do cp "$x" "$w/assets/ui/peakpic/color-$(basename "$x")"; done
{ cat ../package/LICENSES.txt; printf '\n\nThe Quest version also includes musl libc (MIT).\n\n'; cat MUSL-LICENSE.txt; } > "$w/assets/LICENSES.txt"
"$aapt" package -f -m -J "$w/gen" -M AndroidManifest.xml -S res -I "$new"
"$jdk/javac" -nowarn -source 8 -target 8 -encoding UTF-8 -bootclasspath "$kit" -d "$w/cls" $(find src "$w/gen" -name '*.java')
for x in MainActivity EngineService MusicService Heart Puffco; do test -f "$w/cls/com/kovasmokes/phoenixvr/$x.class"; done
dalvik-exchange --dex --min-sdk-version=26 --output="$w/apk/classes.dex" "$w/cls"
cp "$engine" "$w/apk/lib/arm64-v8a/libphoenix.so"
"$aapt" package -f -M AndroidManifest.xml --version-code "$code" --version-name "$version" -S res -A "$w/assets" -I "$new" -F "$w/raw.apk" "$w/apk"
zipalign -f -p 4 "$w/raw.apk" "$w/aligned.apk"
apksigner sign --ks "$key" --ks-pass "file:$pass" --ks-key-alias phoenix --min-sdk-version 26 --out "$out" "$w/aligned.apk"
apksigner verify --min-sdk-version 26 "$out"
echo "Phoenix VR for Quest $version ($code)"
