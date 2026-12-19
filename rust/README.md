# SkyZik for Android · Rust preview

This standalone Rust app uses egui and Android NativeActivity. The preview package is `app.skyzik.preview`. It stores progress separately from the original app and leaves the original installation intact.

<img src="discover.png" width="320" alt="Discover with genre filters and illustrated mountain cards">

The image is a desktop rendering of the mobile UI. Browse nine offline titles, swipe the genre filters, and tap a card to edit progress. Use the slider or step buttons and save. My list shows watched counts and completion. Removing a title requires confirmation.

The landscape art is drawn locally. Live search, remote posters, manual entries, video playback, AniList features and migration from the original app are outside this first preview.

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
