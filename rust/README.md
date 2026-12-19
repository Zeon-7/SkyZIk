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

## TVmaze episodes and schedules

Open **Details → Episodes & schedule** on any series. Choose a season or broadcast year to see episode titles and original air dates. When TVmaze lists a future broadcast with an exact time, the guide shows the next one in India Standard Time. This is the original broadcast schedule. Regional streaming availability may differ.

<img src="guide.png" width="300" alt="Offline episode guide with season picker and original air dates">

The desktop preview above shows the offline guide. On Android, **Refresh from TVmaze** requests the selected show's [public episode list](https://www.tvmaze.com/api#show-episode-list) over HTTPS. It sends the TVmaze series ID and no watch history or API token. Updates last for the current session. On failure, the previous guide remains available. TMDB still supplies optional artwork.

The guide covers all TVmaze seasons, while progress stays tied to the original SkyZik entry. For example, Spy × Family tracks the first 12 episodes. Viewing or refreshing additional seasons never changes that count.

### Data attribution

The bundled [episode data](episodes.json) was adapted from [TVmaze](https://www.tvmaze.com/) on 19 December 2026. Its 672 regular episodes are grouped by TVmaze show ID. Each row retains season, episode number, title, original air date and broadcast timestamp. Specials and other metadata are excluded. This dataset and adaptations of it are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), separately from the app code.

Sources include [Frieren](https://api.tvmaze.com/shows/69956/episodes), [Haikyu](https://api.tvmaze.com/shows/5193/episodes), [Attack on Titan](https://api.tvmaze.com/shows/919/episodes), [Spy × Family](https://api.tvmaze.com/shows/59698/episodes), [Death Note](https://api.tvmaze.com/shows/40/episodes), [Fullmetal Alchemist Brotherhood](https://api.tvmaze.com/shows/2071/episodes), [Demon Slayer](https://api.tvmaze.com/shows/41469/episodes), [Naruto](https://api.tvmaze.com/shows/495/episodes) and [Cowboy Bebop](https://api.tvmaze.com/shows/1121/episodes).

## External viewing

Choose **Details → Open AnimePahe in browser** to open the AnimePahe homepage. Search for the title and use the episode number shown in SkyZik. Return to SkyZik to update and save progress manually.

The shortcut sends only the homepage URL to Android. It does not include the title or watch history. The website controls availability and playback. SkyZik does not embed streams or verify individual episode links.
