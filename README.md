# SkyZik

Keep track of your anime on Android 8.0 and up. Find a series, save it to **My list**, and see how many episodes you have left at a glance.

## Getting started

- **Discover** shows popular series. Search by title and tap a result for details.
- **My list** stores progress on your device. Tap a title, adjust the episode count, then save. You can add titles by hand while offline.
- **Open video** plays a file you select on your device. Episode tracking is manual.

## Data and privacy

SkyZik works without an account. Online searches send your query to Jikan. Cover images come from MyAnimeList. Your watchlist stays on the device, so uninstalling the app clears it.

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
