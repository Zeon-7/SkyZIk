<p align="center">
  <img src="docs/images/skyzik.svg" width="100%" alt="SkyZik — Anime tracker for Android">
</p>

<p align="center">
  <strong>Find a series, save your place, and pick up at the next episode.</strong>
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#build-and-install">Build and install</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="LICENSE">MIT license</a>
</p>

<p align="center">
  <img alt="Version 0.4.0" src="https://img.shields.io/badge/version-0.4.0-39eaf6?style=flat-square&amp;labelColor=121937">
  <img alt="Android 8.0 and above" src="https://img.shields.io/badge/Android-8.0%2B-39eaf6?style=flat-square&amp;labelColor=121937">
  <img alt="Java" src="https://img.shields.io/badge/language-Java-39eaf6?style=flat-square&amp;labelColor=121937">
</p>

## Screenshots

<p align="center">
  <a href="docs/images/discover.png"><img src="docs/images/discover.png" width="31%" alt="Discover with the offline anime selection"></a>&nbsp;
  <a href="docs/images/watchlist.png"><img src="docs/images/watchlist.png" width="31%" alt="My list with episode progress bars"></a>&nbsp;
  <a href="docs/images/progress.png"><img src="docs/images/progress.png" width="31%" alt="Episode counter for a saved series"></a>
</p>

<p align="center"><sub>Discover &nbsp; · &nbsp; My list &nbsp; · &nbsp; Episode tracking<br>SkyZik 0.3.0 on Android 9 with sample watch history</sub></p>

## Using SkyZik

- **Find a show.** Search by title or browse popular anime in Discover. Offline, you can browse a saved catalogue or a small starter selection.
- **Track your episodes.** Tap a series, set your watched count, and choose **Add to list**. To update it later, open **My list**, tap the count to enter an episode number or use the + and − buttons, and tap **Save**.
- **Remove a series.** Choose **Remove**, then confirm to delete its saved count or select **Keep** to retain it.
- **Add your own titles.** Choose **Add a title manually** in My list. This works without a connection.
- **Play a local file.** Tap **Open video** to select a video on your device. Playback uses Android’s built-in codecs. Update your episode count manually after watching.

## AniList

Open **My list → AniList** to enter a username and open its anime list in your browser. **Forget name** removes the saved shortcut. Use **Find on AniList** in a series dialog to search by title.

**Import anime JSON** reads a local AniList GraphQL response up to 4 MiB. The expected query shape is shown below. Save the response as JSON, select it in SkyZik and confirm the merge. This is a one-time import. SkyZik does not authenticate or send progress back to AniList.

```graphql
query AnimeList($user: String!) {
  MediaListCollection(userName: $user, type: ANIME) {
    lists {
      entries {
        progress
        media { id idMal type isAdult episodes title { english romaji } }
      }
    }
  }
}
```

Only entries with type ANIME, a usable title, ID and progress are imported. Adult-flagged entries are skipped. SkyZik matches by MyAnimeList ID when available and otherwise uses the AniList ID. Matching entries keep the higher count. Manual titles remain separate. Scores and list categories are not imported.

## Build and install

[Download the source ZIP](https://github.com/Zeon-7/SkyZIk/archive/refs/heads/main.zip) or clone the repository.

```sh
git clone https://github.com/Zeon-7/SkyZIk.git
cd SkyZIk
```

Open the project in Android Studio. Use JDK 17, Gradle 8.9, Android SDK Platform 34 and Build Tools 34.0.0. Select a device running Android 8.0 or later and run the **app** module.

<details>
<summary>Build from the command line</summary>

With Gradle 8.9 on your path and the Android SDK configured, run the following commands from the repository root.

```sh
gradle :app:assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

On Linux you can also use the [standalone build script](build.sh) with JDK 17 or 21, zip and the SDK packages listed above. Set `ANDROID_HOME` to your SDK directory.

```sh
bash build.sh
adb install -r build/local/SkyZik.apk
```

The standalone script generates a local test key in `~/.android/skyzik-debug.keystore`. Keep using the same signing key for updates. Switching keys can require uninstalling the app, which deletes saved progress. Keep signing keys out of Git.

</details>

## Privacy

SkyZik stores your list and episode counts on your device. There is no account or cloud backup. Clearing app data or uninstalling removes your list.

Opening AniList links shares the selected username or title with AniList through your browser. Imported files stay on your device.

Online catalogue searches send your query to [Jikan](https://jikan.moe/). Cover images load from MyAnimeList. Video playback uses files you select on your device.

## Development

| Area | Source |
| --- | --- |
| Catalogue, watchlist and episode controls | [MainActivity.java](app/src/main/java/app/skyzik/MainActivity.java) |
| Local playback | [Player.java](app/src/main/java/app/skyzik/Player.java) |
| App icon | [logo.xml](app/src/main/res/drawable/logo.xml) |
| Android configuration | [AndroidManifest.xml](app/src/main/AndroidManifest.xml) · [build.gradle](app/build.gradle) |

For a bug report, [open an issue](https://github.com/Zeon-7/SkyZIk/issues/new) with your Android version, steps to reproduce, and what you expected to happen.

Released under the [MIT license](LICENSE).
