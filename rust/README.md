# SkyZik for Android · Rust preview

This standalone Rust app uses egui and Android NativeActivity. The preview package is `app.skyzik.preview`. It stores progress separately from the original app and leaves the original installation intact.

<img src="discover.png" width="320" alt="Home with featured titles and horizontal poster rows"> <img src="progress.png" width="320" alt="Continue watching with sample episode counts">

These desktop renders show the Rust UI at phone width. Use the arrows to browse featured titles, tap Details to track episodes, or choose + My list to save a show. Swipe across shelves to browse more series. Continue watching shows the next episode for series in progress. Tapping a card opens the episode editor. Genres filters the catalogue and My list shows saved series. Removal requires confirmation.

The nine-title offline preview bundles AI-generated illustrations in covers.jpg. Live search, video playback, AniList features and migration from the original app are outside this preview.

## Check the code

Run these commands from the rust directory with stable Rust installed.

```sh
rustup target add aarch64-linux-android
cargo test --locked --lib
cargo check --locked --target aarch64-linux-android
```

## Build a debug APK

Use an Android SDK with platform 34, build tools, JDK 17 and an Android NDK. Set ANDROID_HOME and ANDROID_NDK_HOME to the respective installation directories. From the rust directory run

```sh
cargo install cargo-apk --locked
cargo apk build --lib
```

The preview targets ARM64 devices on Android 8 or newer. APK packaging and on-device behavior still need verification.

## Optional TMDB posters and backdrops

For a local preview, set TMDB_READ_TOKEN privately in the host environment using a TMDB API Read Access Token from [account settings](https://www.themoviedb.org/settings/api). Run the following from this directory with curl installed.

```sh
cargo run --locked --example import_tmdb
cargo test --locked --lib --example import_tmdb
cargo apk build --lib
```

The importer downloads artwork for nine TV series into the ignored artwork directory. Run it again before rebuilding to refresh the images. The token is only needed for the import. Do not commit it or put it in the Android package. The TV ID mapping is in series.rs, checked against [Fribb/anime-lists](https://github.com/Fribb/anime-lists).

Poster rows use portrait images. Featured, episode and Continue watching cards use backdrops. Each missing or unreadable image falls back to the bundled illustration. To restore all illustrations, move artwork out of this directory and rebuild.

When TMDB images are present, Home includes credits with the [TMDB logo](https://www.themoviedb.org/about/logos-attribution) and attribution. This product uses the TMDB API but is not endorsed or certified by TMDB. Review [TMDB's terms](https://www.themoviedb.org/api-terms-of-use) and image rights before distribution.
