# RustPad

<img src="app/android-res/mipmap-xxxhdpi/ic_launcher.png" alt="RustPad icon" width="96" align="right" />

A private, offline notepad for Android written in Rust, with a Slint UI.

RustPad keeps short notes on the device in a simple JSON file. There is no
account, no sync and no network permission. Notes are saved automatically while
you type, with a visual saved state in the editor.

## Features

- **15 languages** — English, Arabic, Spanish, French, German, Portuguese,
  Russian, Hindi, Urdu, Persian, Chinese (Simplified), Japanese, Korean,
  Turkish and Indonesian. The app follows the phone language automatically,
  mirrors the UI for RTL (Arabic, Urdu, Persian), auto-aligns notes by their own
  script, and bundles Noto fonts for Arabic, Devanagari, CJK, Latin and
  Cyrillic so every language renders cleanly offline.
- **Minimal notes list** with title, one-line preview and a relative "edited" time.
- **Instant search** across titles and bodies (case-insensitive).
- **Distraction-free editor** directly on AMOLED black — title, multiline body,
  and subtle save status.
- **Autosave** — edits are kept in memory immediately, debounced to disk after
  700 ms, and flushed when leaving the editor or when Android pauses / stops /
  destroys the activity.
- **Delete confirmation** before a note is removed for good.
- **Empty states** for a fresh notebook and for searches with no matches.
- **Android integration** — safe-area insets, on-screen keyboard handling, and
  the system Back button closes the editor or confirmation dialog first.
- **Rust all the way down** — no Kotlin, Java, Gradle or WebView. `NativeActivity`
  loads the Rust `cdylib`; the UI is compiled from `.slint` markup at build time.

## Download & install

Every push to `main` builds an installable, optimized **release** beta APK
for `arm64-v8a` (modern Android phones) in GitHub Actions (debug-signed for
sideloading).

1. Open the latest successful **Build** workflow run:
   <https://github.com/Animeking138/rustpad/actions/workflows/android.yml>
2. Download the **`rustpad-beta-apk`** artifact and unzip it to get
   `rustpad-beta.apk`.
3. Install it on a phone with USB debugging enabled:

   ```sh
   adb install -r rustpad-beta.apk
   ```

   Or copy the APK to the phone and open it, allowing "install unknown apps"
   for the file manager when prompted.

The APK is debug-signed (suitable for sideloading and beta testing, not for
publishing to an app store) and requires Android 8.0 (API 26) or newer.

Prefer the command line?

```sh
gh run download -R Animeking138/rustpad -n rustpad-beta-apk
```

## Using RustPad

- Tap **+** to start a new note. A draft is only stored once it has a title or
  body; leaving an empty draft simply discards it.
- Tap any card to open a note. The top bar shows `Saving…`, `Saved` or
  `Couldn't save — retrying`.
- Use the trash button in the editor to delete a note. Both the on-screen
  dialog and the system Back button can cancel it.
- Clearing every character of an existing note removes it right away; leaving an
  empty draft discards it.
- Notes are ordered by most recent edit.

### Where notes are stored

On Android, notes live in the app's private internal storage:

```text
/data/user/0/dev.animeking.rustpad/files/rustpad/notes.json
```

The file is written atomically (temporary file, `fsync`, rename). If the JSON is
ever unreadable, RustPad moves it aside to `notes.corrupt.json` and starts with
an empty list instead of crashing, so a later save cannot overwrite it.

## Project layout

```text
.
├── app/                          # Android app crate: cdylib + UI wiring
│   ├── Cargo.toml                # Slint per-target backends + cargo-apk2 metadata
│   ├── build.rs                  # compiles ui/main.slint with slint-build
│   ├── examples/desktop.rs       # desktop preview entry point
│   ├── src/lib.rs                # state machine, callbacks, android_main, autosave
│   ├── ui/                       # Slint UI
│   │   ├── fonts/                # bundled Noto fonts (Arabic, Devanagari, CJK, Latin/Cyrillic) + OFL licenses
│   │   ├── main.slint            # window, safe area, Back handling, delete dialog
│   │   ├── notes-view.slint      # header, search, hairline list, empty state, FAB
│   │   ├── editor-view.slint     # top bar, title, full-bleed multiline editor
│   │   ├── icons.slint           # small drawn glyphs
│   │   ├── note-item.slint       # NoteItem struct shared with Rust
│   │   └── theme.slint           # AMOLED black & orange palette
│   └── android-res/              # adaptive icon, legacy PNGs, colors
├── core/                         # pure note logic + persistence (no UI/Android deps)
│   ├── src/i18n.rs               # Language enum, locale detection, all translations
│   └── src/lib.rs                # Note, Notebook, search, timestamps, atomic save
├── scripts/generate_icons.py     # regenerates legacy launcher PNGs (stdlib only)
└── .github/workflows/android.yml # core tests + arm64 APK build and verification
```

The split keeps `rustpad-core` fast to test on any host. The `app` crate reuses
the same callbacks for Android and the desktop preview.

## How it fits together

1. `android_main` grabs the app's private data directory from `android-activity`,
   loads `notes.json` (if present), and initializes Slint's Android backend with
   a lifecycle listener.
2. The Slint UI emits callbacks (`new-note`, `open-note`, `title-changed`,
   `body-changed`, `search-changed`, `flush-notes`, …). Rust owns the notebook,
   current editor fields, query and dirty flag.
3. Each edit updates the in-memory note. A zero-id draft gets a fresh id on its
   first non-empty character, then `unsaved` starts a 700 ms Slint `Timer` that
   writes the notebook atomically. On `Pause`, `Stop`, `Destroy` or `SaveState`,
   the event listener flushes immediately.
4. The list model is rebuilt from `Notebook::search(query)` and handed to Slint
   as a `VecModel<NoteItem>`.

## Development

CI is the source of truth for builds and runs no local compile required. To work
locally on a desktop Linux machine, install the Rust stable toolchain, then:

```sh
# run storage/logic tests (fast, no GUI dependencies)
cargo test -p rustpad-core

# preview the actual UI in a native window with winit + FemtoVG
cargo run -p rustpad --example desktop
```

For the desktop preview, install the usual Slint/FemtoVG Linux packages such as
`pkg-config`, `libfontconfig1-dev`, `libfreetype6-dev` and `libssl-dev`. Set
`RUSTPAD_DATA_DIR=/some/folder` to choose where preview notes are stored.

### Building the APK locally

Prerequisites:

- Rust stable with the `aarch64-linux-android` target (`rustup target add aarch64-linux-android`)
- JDK 17
- Android SDK with platform `android-34`, build-tools `34.0.0`, platform-tools,
  and NDK `30.0.16248370` (r30 — required to match Slint's prebuilt Skia
  `libc++` ABI)
- `cargo-apk2` (`cargo install cargo-apk2 --locked`)
- `ANDROID_HOME` and `ANDROID_NDK_ROOT` pointing at the SDK and NDK

Then:

```sh
cd app
cargo apk2 build --lib --release
# output APK: target/release/apk/rustpad.apk (sign with apksigner if unsigned)
```

CI does the same on a clean Ubuntu runner: frees disk space, installs the SDK,
build-tools and NDK, installs `cargo-apk2`, runs `cargo apk2 build --lib --release`
from `app/`, signs and aligns the APK for sideloading if needed, verifies the
launcher activity, signature, `arm64-v8a` native library, page alignment, and
that no `std::__ndk1` / `std::` symbols remain unresolved before uploading
`rustpad-beta.apk`. The `Core tests` job runs `cargo test -p rustpad-core`.

## Design notes

- **Palette:** AMOLED black `#000000`, surface `#0C0C0C`, hairline `#1A1A1A`,
  text `#F5F5F5`, orange accent `#FF7A1A`, muted grey `#8E8E8E`.
- **No extra permissions:** the manifest generated by `cargo-apk2` contains only
  the launcher activity and optional Vulkan feature; there is no `INTERNET`
  permission.
- **Single ABI:** `arm64-v8a` keeps CI time and APK size down. Adding
  `x86_64-linux-android` to `build_targets` in `app/Cargo.toml` (and to the
  workflow's rustup targets) would enable the x86_64 emulator.
