# Scientific Calculator

[![Download for Windows](https://img.shields.io/badge/Download-Windows_PC-1b2a4a?style=for-the-badge)](https://github.com/mojumderopi/scientific-calculator-cse101/releases/latest/download/Scientific-Calculator-Windows.exe)
[![Download for Android](https://img.shields.io/badge/Download-Android_phone-3f7d4e?style=for-the-badge)](https://github.com/mojumderopi/scientific-calculator-cse101/releases/latest/download/Scientific-Calculator-Android.apk)

- **Windows 10 and 11:** open the file. If Windows warns you, choose More info, then Run anyway.
- **Android 8 and newer:** open the file and allow your browser to install apps when Android asks.

The warnings appear because the apps are not from a store and have no paid certificate.

A scientific calculator in the class of the Casio fx-991, as a website and as an app for computers and phones. It gives exact answers where it can (`sin(15)` is `(√6-√2)/4`), works offline and needs no account. The maths is one Rust engine, `calc-core`, compiled to WebAssembly.

It began as a Python/Tkinter project for CSE101. That version is still in the history, at commit [`297d741`](https://github.com/mojumderopi/scientific-calculator-cse101/tree/297d741).

**Status:** the Windows and Android apps are ready to download. The website works but is not published yet, and the macOS and Linux apps have not been built or tested. See [plan.md](plan.md) for the roadmap.

## Features

- **Exact results:** fractions, square roots and multiples of π, each with a 15-digit decimal form
- **Textbook input:** fractions, roots, powers and integrals look as they do on paper, from the keyboard or the keypad, with the answer shown as you type
- **Equations:** quadratic to quartic, 2 to 4 unknowns, and a numeric solver for anything else in x
- **Calculus:** definite integrals, derivatives, sums, products and function tables
- **Matrices, vectors and complex numbers,** with exact entries
- **Statistics:** summary values, straight-line and parabola regression, and the normal, binomial and Poisson distributions
- **Base-N, units and constants:** 32-bit binary, octal and hex, unit conversion, and 42 CODATA 2022 constants
- **Quick bar:** press Ctrl+K and type `5 km to mi` or `x^2-5x+6=0`
- **Memory and history,** kept on your own device
- **Clear errors:** `2 3` gives "Missing operator between two numbers"

| Input | Exact | Decimal |
| :--- | :--- | :--- |
| `0.1+0.2` | `3/10` | `0.3` |
| `1/(1+sqrt(2))` | `√2-1` | `0.414213562373095` |
| `sin(15)` in degrees | `(√6-√2)/4` | `0.258819045102521` |
| `ln(2)` | none | `0.693147180559945` |

As on a Casio fx-991, implied multiplication goes before division, so `6÷2(1+2)` is 1 and `6÷2×(1+2)` is 9.

## Set up

You need:

- [Rust](https://rustup.rs) (tested with 1.101). On Windows, also the Visual Studio C++ build tools.
- [Node.js](https://nodejs.org) 22.17 or newer (tested with 26).

Run this once from the project folder. It adds the WebAssembly target, the tool that connects it to JavaScript, and the web packages. The tool's version must match the one in `calc-core/Cargo.toml`.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --root target/tools
cd web
npm install
```

## Run the website

From the `web` folder:

```bash
npm run engine
npm run dev
```

`npm run engine` compiles the Rust engine for the browser. Repeat it after changing any Rust code. `npm run build` makes the finished site in `web/build`, which any static host can serve.

## Test

```bash
cargo test
```

From the `web` folder, after `npm run engine`:

```bash
npm run check
npm test
```

## Build the desktop app

From the `web` folder:

```bash
npm run app
```

The installer appears in `target/release/bundle`. This builds for the system you are on. Linux needs the [Tauri system packages](https://v2.tauri.app/start/prerequisites/#linux) first.

## Build the Android app

You need Java 21, and from Google's Android SDK: platform 37, build tools 37.0.0 and NDK 29.0.14206865. [Tauri's guide](https://v2.tauri.app/start/prerequisites/#android) shows how to get them. Tell the build where they are; in PowerShell, for example:

```powershell
$env:JAVA_HOME = "C:\path\to\jdk"
$env:ANDROID_HOME = "C:\path\to\sdk"
$env:NDK_HOME = "$env:ANDROID_HOME\ndk\29.0.14206865"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

Then, from the `web` folder:

```bash
npm run android
```

The APK appears in `web/src-tauri/gen/android/app/build/outputs/apk/universal/release`. It runs on Android 8 and newer.

Without a release key, the APK is signed with your computer's debug key, which is fine for your own phone. To use a release key, make one with Java's `keytool` and describe it in `web/src-tauri/gen/android/keystore.properties`, which git ignores:

```properties
storeFile=C:/path/to/release.p12
keyAlias=calculator
password=...
```

Keep a backup of the key. Android only installs an update that is signed with the same key as the installed app.

## Publish

Neither workflow has run yet. Version 0.2.0 was built on a PC and uploaded by hand.

- **Website:** in the repository settings, set Pages > Source to "GitHub Actions". Then start the "Website" workflow from the Actions tab.
- **Desktop app:** set the new version in `web/package.json`, then push a tag with the same version, such as `v0.1.0`. The "Desktop release" workflow builds installers for Windows, macOS and Linux and puts them in a draft release. It does not build the Android app, so add the signed APK to the draft as `Scientific-Calculator-Android.apk`. Check the draft, then publish it. The download buttons always get the newest published release, so keep the file names the same.

## Use it from Rust

```rust
use calc_core::{Context, evaluate_real};

let value = evaluate_real("sin(15)", &Context::default())?; // degrees by default
assert_eq!(value.to_exact().as_deref(), Some("(√6-√2)/4"));
assert_eq!(value.to_decimal(), "0.258819045102521");
```

## Project layout

- `calc-core`: the Rust engine. `parser.rs` turns text into an expression, `value.rs` holds exact and decimal arithmetic, `wasm.rs` is the JavaScript API, and each mode has its own file
- `web`: the website, in SvelteKit. `src/lib` has the calculator and shared parts, `src/routes` has one folder per page
- `web/src-tauri`: the desktop and Android apps, a Tauri window around the same site. `gen/android` is the Android Studio project
- `.github/workflows`: publishing
- `plan.md` and `architecture_review.md`: roadmap and design decisions

## License

No license file is included in this repository.
