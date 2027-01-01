# Spooky

Hold a key, speak, and your words land in whatever app you are using. Recognition runs on your own computer with [TinyASR](https://github.com/dkaraush/tinyasr); audio is never uploaded.

[Website](https://iamred-one.github.io/spooky-voice/) · [Download for Windows](https://github.com/iamRed-One/spooky-voice/releases/latest)

## Desktop app

Needs [Rust](https://rustup.rs) and Node.js.

```
cd desktop
npm ci
npx tauri build     # makes the installer in target/release/bundle/nsis
npm run dev         # only the screens, in a browser with made-up data
```

Hold Left Alt, speak, let go. Tap twice for hands-free, Esc to cancel.

## Command line

The first run downloads a language model (about 33 MB for English).

```
cargo run --release -p tinyasr-voice -- mic en          # speak, press Enter to stop
cargo run --release -p tinyasr-voice -- file en talk.wav
cargo run --release -p tinyasr-voice -- langs
```

On Windows with the GNU toolchain, put [w64devkit](https://github.com/skeeto/w64devkit) `bin` on `PATH`. On Linux, install `libasound2-dev`.

## Layout

| Folder | What |
|---|---|
| `shared/` | Library and `tav` command: model download, microphone, resampling, transcript |
| `desktop/` | The Windows app: Svelte screens, Tauri backend, and `win-input` for the shortcut and typing |
| `vendor/tinyasr/` | Unmodified copy of the engine, because the version on crates.io is out of date |
| `docs/DESIGN.md` | UI design |
| `site/` | The website, see `docs/SITE.md` |

## Licence

Copyright (C) 2026-2027 Ridwan Ambali. Spooky for desktop is free software under the GNU General Public License, version 3 or later: see [LICENSE](LICENSE). If you pass on a changed version, you must share its source under the same terms. It comes with no warranty.

The licence covers the code, not the identity: please give your own version another name and another icon than Spooky and its ghost bird.

Parts by others keep their own licences: TinyASR and its models (Apache-2.0), Silero VAD (MIT), the sounds from [Hex](https://github.com/anomalyco/hex) (MIT, `desktop/src/sounds/LICENSE`) and the Inter font (SIL Open Font License). The installer includes the notices of everything it contains.

Before sending a large change, open an issue first, so that we can agree on how it may be used.
