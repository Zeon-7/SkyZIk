# SkyZik

Independent Android 8+ anime tracker and local video player. The supplied Tsuzuku release archives contained documentation and screenshots, so this project implements a subset of the described features from scratch. No Tsuzuku code, services, artwork or credentials are bundled.

## Use

Discover loads popular anime from Jikan. Search sends your keywords to api.jikan.moe. Poster images load from cdn.myanimelist.net. Tap a series to save it or update the number watched. My list works offline and accepts manual titles. Open video uses the Android file picker and device codecs. Tracking is manual. There is no streaming provider, download service, social backend or account sync.

## Build

Open this folder in Android Studio with Gradle 8.9 and JDK 17. Install Android SDK Platform 34 and Build Tools 34.0.0. Run the app module, or use an installed Gradle with `gradle :app:assembleDebug`.

The standalone Linux build used for the test APK needs JDK 17 or 21, zip and the same SDK packages. Export ANDROID_HOME pointing at the SDK and run `bash build.sh`. Output is build/local/SkyZik.apk. The script creates a local test key under ~/.android on first use. Keep keys private. A differently signed build requires uninstalling the previous build, which clears local data. For distribution use your own permanent signing key.

## Edit

- app/src/main/java/app/skyzik/MainActivity.java contains catalogue, list, progress and styling.
- app/src/main/java/app/skyzik/Player.java plays user-selected media.
- app/src/main/res/drawable/logo.xml contains the launcher artwork.
- app/src/main/AndroidManifest.xml defines the app label and permission.

## Smoke test

Open My list with airplane mode on, add a title, increment progress, save and reopen. Check the count persists. Remove the title. Connect to the internet and search for a series. Open a compatible MP4, pause, rotate and return to the list.
