#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tools="${BUILD_TOOLS:-$ANDROID_HOME/build-tools/34.0.0}"
jar="${ANDROID_JAR:-$ANDROID_HOME/platforms/android-34/android.jar}"
src=app/src/main
out=build/local
rm -rf "$out"
mkdir -p "$out"/{classes,gen}
sed 's/<manifest /<manifest package="app.skyzik" /' "$src/AndroidManifest.xml" > "$out/AndroidManifest.xml"
"$tools/aapt2" compile --dir "$src/res" -o "$out/resources.zip"
"$tools/aapt2" link -I "$jar" --manifest "$out/AndroidManifest.xml" --min-sdk-version 26 --target-sdk-version 34 --version-code 2 --version-name 0.2.0 --java "$out/gen" -o "$out/raw.apk" "$out/resources.zip"
java -m jdk.compiler/com.sun.tools.javac.Main -encoding UTF-8 -source 8 -target 8 -bootclasspath "$tools/core-lambda-stubs.jar:$jar" -d "$out/classes" "$out/gen/app/skyzik/"*.java "$src/java/app/skyzik/"*.java
"$tools/d8" --min-api 26 --lib "$jar" --output "$out" "$out/classes/app/skyzik/"*.class
(cd "$out" && zip -q raw.apk classes.dex)
"$tools/zipalign" -f 4 "$out/raw.apk" "$out/aligned.apk"
key="${HOME}/.android/skyzik-debug.keystore"
mkdir -p "$(dirname "$key")"
if [[ ! -f "$key" ]]; then
  keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey -dname "CN=SkyZik Debug" -keyalg RSA -keysize 2048 -validity 10000
fi
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --out "$out/SkyZik.apk" "$out/aligned.apk"
"$tools/apksigner" verify --verbose "$out/SkyZik.apk"
