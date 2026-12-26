<div align="center">

# RAGNA Voice

#### Hold a key, speak, release. The transcript lands in whatever app has focus.

[![Latest release](https://img.shields.io/github/v/release/ragna-ai/ragna-voice?style=flat)](https://github.com/ragna-ai/ragna-voice/releases/latest)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat)](#license)
[![No telemetry](https://img.shields.io/badge/telemetry-none-brightgreen?style=flat)](#privacy)

</div>

**[Download RAGNA Voice for Mac](https://github.com/ragna-ai/ragna-voice/releases/latest)** (Apple Silicon, macOS 14 or later)

RAGNA Voice lets you dictate into any app on your Mac. It sits in the menu bar and turns your speech into text right on your computer. Your audio never leaves it. It's free and open source.

## Install

1. Open the [latest release](https://github.com/ragna-ai/ragna-voice/releases/latest) and download the `RAGNA-Voice-….zip` file.
2. Unzip it, move **RAGNA Voice** to your Applications folder and open it.
3. Allow the two permissions it asks for:
   - **Microphone**, to hear you while you hold the keys.
   - **Accessibility**, to paste the text into the app you're using.

The app is signed and notarized by Apple. There is no Dock icon: look for the **R** in the menu bar. The first launch can take a little longer to get ready.

## Dictate

1. Click where you want the text to go.
2. Hold `Control` + `Option` + `Space` and speak.
3. Release the keys. The text appears at your cursor.

Changed your mind? Press `Esc` while still holding the keys, and nothing is pasted. A single dictation can be up to 5 minutes long.

## Dictate in other languages

The app comes with a small Model (the speech recognition file) that understands **English only**. For German or another language:

1. Click the **R** in the menu bar and choose **Settings…**
2. Under **Model**, download one marked **multilingual**. When it has finished, click **Use**. Larger Models are more accurate but slower.
3. Under **General**, pick your dictation language, or leave it on **Automatic**.

The app itself is available in English and German.

## Something not working?

| Problem | What to do |
|---|---|
| Nothing is pasted | Your text is on the clipboard, so press `⌘V`. Then check **Settings → Permissions** for Accessibility. |
| Nothing happens when you hold the keys | Check **Settings → Permissions** for Microphone. Very short or silent recordings are ignored on purpose. |
| The text comes out in English, or wrong | Use a multilingual Model and choose your language, as described above. |

Still stuck? [Open an issue](https://github.com/ragna-ai/ragna-voice/issues).

## Privacy

- **Your audio stays on your Mac.** Speech recognition runs inside the app, using [whisper.cpp](https://github.com/ggml-org/whisper.cpp).
- **Nothing is recorded to disk.** Audio is only held in memory and discarded after transcription.
- **No history.** The app forgets the text once it's pasted. It stays on your clipboard until you copy something else.
- **One network call:** downloading a Model from Hugging Face, and only when you click Download. There is no analytics, no crash reporting and no update check, so look at the [releases page](https://github.com/ragna-ai/ragna-voice/releases) for new versions.

## Build from source

You need an Apple Silicon Mac, Xcode's command line tools, [CMake](https://cmake.org) and stable Rust.

```sh
git clone --recurse-submodules https://github.com/ragna-ai/ragna-voice.git
cd ragna-voice
cargo xtask run    # build, bundle (with the Model) and launch the app
cargo xtask ci     # fmt, clippy, tests: run before every commit
```

### Run in development

```sh
cargo xtask run                                # build, sign and launch RAGNA Voice Dev.app
tail -f target/ragna-voice.log                 # follow the dev app's log
RUST_LOG=debug cargo xtask run                 # log every Dictation event and effect
RAGNA_VOICE_DEMO_OVERLAY=1 cargo xtask run     # keep the overlay on screen with a fake Recording
RAGNA_VOICE_SIGN_IDENTITY="Apple Development: …" cargo xtask run  # keep permissions across rebuilds
cargo run -p ragna-voice                       # bare binary; permission grants go to the terminal
RAGNA_VOICE_MODEL=path/to/ggml-base.en.bin \
  cargo run -p ragna-voice-cli -- transcribe f.wav  # headless pipeline, no mic or Hotkey
RAGNA_VOICE_MODEL=path/to/ggml-base.en.bin \
  cargo test -- --ignored                      # tests that need a real Model
cargo xtask models                             # download the bundled Model to target/models
cargo xtask icons                              # render the icons to target/icons
cargo xtask licences                           # regenerate the licence texts shipped in the app (after dependency changes)
```

`cargo xtask run` quits the installed release first, since both answer the same Hotkey. Reopen it from /Applications afterwards. Dev builds are signed ad-hoc, so each rebuild starts with no permissions. That is on purpose: it keeps the first-run permission flow tested.

### How it's built

The interface uses [egui](https://github.com/emilk/egui). The code is a Cargo workspace of focused crates. The core never depends on the OS or the UI.

| Crate | What it does |
|---|---|
| `crates/core` | Dictation domain model and state machine. Pure, no OS deps |
| `crates/audio` | Microphone capture into an in-RAM Recording |
| `crates/transcribe` | whisper.cpp bridge: Recording to Transcript |
| `crates/models` | Model store: bundled Model plus user-initiated downloads |
| `crates/platform` | Hotkey, Esc cancel, Insertion, permissions, notifications |
| `crates/ui-egui` | Settings, first-run wizard, waveform overlay |
| `crates/icon` | The mark (rounded square with an R), drawn in code: menu bar and app icon |
| `apps/ragna-voice` | The menu-bar app |
| `apps/ragna-voice-cli` | Headless frontend over the same crates |
| `xtask` | Repository automation (`cargo xtask <task>`) |

See [`docs/architecture.md`](docs/architecture.md) for layering, [`CONTEXT.md`](CONTEXT.md) for the domain vocabulary and product invariants, and [`docs/adr/`](docs/adr) for decisions.

### Contributing

Read [`AGENTS.md`](AGENTS.md) (binding rules for humans and agents) and [`CLAUDE.md`](CLAUDE.md) (day-to-day working instructions). Run `cargo xtask ci` before every commit.

## License

Copyright (C) 2026 Sven Stadhouders.

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

The RAGNA name and the RAGNA Voice mark (the rounded square with an R, drawn by `crates/icon`) are trademarks of Sven Stadhouders. The code licence grants no rights to them. Forks and modified versions must use their own name and icon. See [TRADEMARKS.md](TRADEMARKS.md).
