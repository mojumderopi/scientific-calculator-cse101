# Scientific Calculator Project Plan

## Goal

Build a super responsive, accurate, user-friendly scientific calculator with **Casio fx-991EX / fx-991CW (ClassWiz)** level engineering capabilities—far beyond Google's default calculator—that works:

1. As a **public website** where anyone can search and calculate immediately with **no sign-up**.
2. As a **downloadable, installable app** (desktop first, mobile later) from a single codebase.

---

## 1. Core Architectural Decision: Rust + WebAssembly (WASM)

Python + Tkinter was useful for the initial prototype, but it has hard limits for shipping both a fast web app and lightweight downloadable apps:
- Python/Tkinter cannot run smoothly inside a normal browser without heavy runtimes.
- Bundled Python desktop apps are large and sluggish compared to native/web apps.

**Decision:** Write **one math engine in Rust** and reuse it everywhere:
- **Web app:** Compile the Rust engine to **WebAssembly (WASM)** so it runs right in the browser at near-native speed.
- **Desktop app (Windows / macOS / Linux):** Wrap the same UI + native Rust engine with **Tauri v2** (~5–15 MB installers vs. ~150 MB for Electron).
- **Mobile (later):** Tauri v2 also targets Android and iOS from the same codebase.

| Option | Speed | Accuracy | Web + Desktop Share | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **Python + Tkinter** (previous draft) | Medium | Good | Poor (requires rewrite for web) | Replaced |
| **TypeScript only** | Fast | Okay (needs JS big-decimal libs) | Great | Faster to start, weaker for heavy matrix/calculus math |
| **Rust + WASM + Tauri** | Very fast | Excellent | Excellent (1 engine, all platforms) | **Selected** |

---

## 2. Where Should Calculations Happen?

**100% client-side (on the user's device / inside the browser).**

- **Instant feel:** Live result previews as the user types (sub-millisecond latency).
- **Zero backend cost:** No compute servers to scale during exam season.
- **Offline by default:** Works in classrooms or on flights via a PWA (Progressive Web App) and the desktop app.
- **No sign-up needed:** History and memory variables (`A–F`, `Ans`) live in `localStorage` / local device storage.

Only static hosting (e.g., Cloudflare Pages, Netlify, or Vercel) is needed to serve the website and host downloadable installers.

---

## 3. Mathematical Engine (`calc-core`)

Casio fx-991 calculators primarily need **exact rational/surd arithmetic** + **fast, accurate numerical methods** rather than a full symbolic CAS like Mathematica. Build the Rust engine (`calc-core`) in layers:

1. **Parser & AST**
   - Custom recursive-descent or Pratt parser in Rust.
   - Support Casio-style input: implicit multiplication (`2pi`, `2(3+4)`, `3sin(30)`), `DEG / RAD / GRAD` modes, `Ans`, and variables (`A–F`, `x`, `y`).
   - Clear, user-friendly error messages explaining *why* an expression failed.
2. **High-Precision & Exact Number Layer**
   - Avoid raw IEEE-754 `f64` for user-facing results (prevents `0.1 + 0.2 = 0.30000000000000004` and `sin(180°) ≈ 1.22e-16`).
   - Use **arbitrary-precision decimals / big integers** (e.g., `dashu`, `rust_decimal`, or `bigdecimal`) plus **exact fractions** (`num-rational`) to support Casio's **`S⇔D` toggle** (switching between exact fraction / multiple of `π` or `√` and decimal).
   - Add **complex numbers** (`num-complex`) for `CMPLX` mode (`a + bi` and polar `r∠θ`).
3. **Engineering Modules**
   - **Linear Algebra (`nalgebra`):** Matrices (up to 4×4 or larger: determinant, inverse, transpose), Vectors (dot, cross, angle, magnitude), simultaneous equation solver (2–4+ unknowns), polynomial root finder (degree 2–4).
   - **Numerical Calculus & Solver:** Definite integrals (`∫`, Simpson's / Gauss-Kronrod rule), derivatives (`d/dx`, central difference), and `SOLVE` (Newton-Raphson / Brent's method).
   - **Statistics & Distributions:** Mean, std dev, variance, linear/quadratic regression, Normal/Binomial/Poisson PDF/CDF.
   - **Base-N & Utilities:** Binary/Octal/Hex conversions and bitwise ops, scientific constants (CODATA), and unit conversions.

---

## 4. Recommended Full Tech Stack

- **Math Engine:** Rust (`calc-core` crate) + `wasm-bindgen`
- **Frontend UI:** React or Svelte + TypeScript + Tailwind CSS (Vite)
- **Natural Textbook Display:**
  - **MathLive** for the interactive input field (stacked fractions, integrals, roots, matrices).
  - **KaTeX** for fast rendering of results and history entries.
- **App Packaging:** **Tauri v2** (desktop installers + future mobile)
- **Web App:** Static SPA + **PWA** (Service Worker for offline support and install prompt)
- **UX Pattern:** A **Search / Quick-Calc bar** at the top (type `sin(30)+sqrt(2)`, `5 km to mi`, or `solve x^2-5x+6=0` directly) alongside the classic scientific button pad.

---

## 5. Step-by-Step Roadmap

### Phase 1 — Core Rust Engine (`calc-core`)
- Set up a workspace with a `calc-core` Rust crate and comprehensive unit tests.
- Implement the tokenizer, parser, evaluator, `DEG/RAD/GRAD` modes, exact decimals/fractions (`S⇔D`), and descriptive errors.
- Compile to WASM and verify it runs in a minimal test page.

### Phase 2 — Core Web Calculator (MVP)
- Build a responsive UI (desktop + mobile) with MathLive/KaTeX, keyboard shortcuts, scientific keypad, live preview, local history, and the quick-search bar.
- Ship publicly with zero sign-up and PWA offline support.

### Phase 3 — Casio fx-991 Engineering Modes
- Add modes iteratively:
  - **Complex** (`a + bi`, `r∠θ`)
  - **Equation / Polynomial Solver**
  - **Matrix & Vector**
  - **Calculus** (`∫`, `d/dx`, `SOLVE`)
  - **Table** (`f(x)`)
  - **Statistics & Distributions**
  - **Base-N** (BIN/OCT/DEC/HEX + bitwise)
  - **Scientific Constants & Unit Converter**

### Phase 4 — Downloadable App & Growth
- Package with **Tauri v2** for Windows, macOS, and Linux, and add a direct Download page on the website.
- Add dedicated SEO-friendly tool URLs (e.g., `/matrix`, `/integral`, `/quadratic-solver`) that all load the same instant client-side calculator.

---

## 6. Open Decisions

- **Frontend framework:** decided, Svelte (SvelteKit)
- **Target platform priority:** Windows desktop + Web first, then macOS/Linux/Android/iOS
