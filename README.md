# Scientific Calculator

A scientific calculator engine written in Rust. It gives exact answers where it can (`sin(15)` is `(√6-√2)/4`) and runs natively or in the browser through WebAssembly.

It began as a Python/Tkinter project for CSE101. That version is still in the history, at commit [`297d741`](https://github.com/mojumderopi/scientific-calculator-cse101/tree/297d741).

**Status:** the engine works, with a small test page for the browser. The full calculator interface is not built yet; see [plan.md](plan.md) for the roadmap.

## Features

- **Exact results:** fractions, square roots and multiples of π, each with a 15-digit decimal form
- **Functions:** `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `log` (base 10), `ln`, `sqrt` or `√`, powers, `!` and `%`
- **Angles:** degrees, radians and gradians
- **Casio-style input:** `2pi`, `3sin(30)`, `Ans`, and the variables `A`–`F`, `x` and `y`
- **Clear errors:** `2 3` gives "Missing operator between two numbers"

| Input | Exact | Decimal |
| :--- | :--- | :--- |
| `0.1+0.2` | `3/10` | `0.3` |
| `1/(1+sqrt(2))` | `√2-1` | `0.414213562373095` |
| `sin(15)` in degrees | `(√6-√2)/4` | `0.258819045102521` |
| `ln(2)` | none | `0.693147180559945` |

As on a Casio fx-991, implied multiplication goes before division, so `6÷2(1+2)` is 1 and `6÷2×(1+2)` is 9.

## Build and test

Install the current stable [Rust](https://rustup.rs) (tested with 1.101). On Windows you also need the Visual Studio C++ build tools. Then run these from the project folder:

```bash
cargo build
cargo test
```

## Run it in the browser

Do this once, to add the WebAssembly target and the tool that connects it to JavaScript. The tool's version must match the one in `calc-core/Cargo.toml`.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
```

Build the engine for the browser, and repeat this after changing any Rust code:

```bash
cargo build -p calc-core --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir wasm-test/pkg target/wasm32-unknown-unknown/release/calc_core.wasm
```

Serve the test page with any static file server. With Python:

```bash
python -m http.server 8080 -d wasm-test
```

Open <http://localhost:8080>. It should say "Checks: 11 of 11 passed", and you can type your own expressions. Opening `index.html` directly from disk does not work, because browsers block WebAssembly there.

## Use it from Rust

```rust
use calc_core::{Context, evaluate};

let value = evaluate("sin(15)", &Context::default())?; // degrees by default
assert_eq!(value.to_exact().as_deref(), Some("(√6-√2)/4"));
assert_eq!(value.to_decimal(), "0.258819045102521");
```

## Project layout

- `calc-core/src/parser.rs`: turns text into an expression
- `calc-core/src/value.rs`: exact and decimal arithmetic
- `calc-core/src/lib.rs`: the public Rust API
- `calc-core/src/wasm.rs`: the JavaScript API
- `calc-core/tests/engine.rs`: tests
- `wasm-test/index.html`: browser test page
- `plan.md` and `architecture_review.md`: roadmap and design decisions

## License

No license file is included in this repository.
