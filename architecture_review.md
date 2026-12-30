# Architecture Devil's Advocate & Expanded Math Modules

This document challenges the decisions made in [plan.md](plan.md), evaluates whether each decision still holds up, and lists additional math modules tailored for engineering and STEM students.

---

## Part 1: Arguing Against Our Own Choices

### 1. Rust + WASM vs. TypeScript-Only

**Argument against Rust + WASM:**
- **Slower initial velocity:** Writing a parser, exact-number layer, and WASM bindings (`wasm-bindgen`) in Rust takes noticeably longer upfront than writing TypeScript.
- **Unnecessary speed for basic arithmetic:** Evaluating `sin(30) + 5 * sqrt(2)` takes microseconds in JavaScript—users will never feel the difference between Rust and JS for normal expressions.
- **WASM boundary overhead:** Every keystroke / live preview crosses the JS ↔ WASM boundary and serializes ASTs, results, and errors.
- **Existing JS ecosystem:** Libraries like `decimal.js`, `mathjs`, and `nerdamer` already exist and work out of the box in the browser.

**Verdict — Still agree with Rust + WASM (with one caveat):**
- Once you move past basic arithmetic into **exact rational/surd math, 4×4+ matrices, eigenvalues, adaptive integration, and equation solvers**, Rust's type safety, predictable precision, zero-GC performance, and shared native target for Tauri pay off heavily.
- **Caveat:** If your #1 goal is getting a live website in front of users in a week, a TypeScript prototype is faster. If you're building a long-term, rock-solid engineering tool (and don't mind the Rust learning curve), **Rust + WASM remains the best choice.**

---

### 2. 100% Client-Side vs. Backend / Hybrid

**Argument against 100% client-side:**
- **No heavy CAS on the server:** You can't run SymPy or SageMath server-side for arbitrary symbolic integrals or messy ODEs without keeping the browser bundle huge.
- **Harder debugging in the wild:** Without a server logging requests, you won't automatically know which expressions or edge cases users type that fail (unless you add opt-in telemetry later).

**Verdict — Strongly agree with 100% client-side:**
- For a Casio fx-991-class calculator, instant keystroke feedback, **zero server bills during exam week**, offline classroom use, and "no sign-up / total privacy" easily outweigh having a giant symbolic server.

---

### 3. Tauri v2 vs. Pure PWA / Electron

**Argument against Tauri v2:**
- **OS WebView inconsistencies:** Tauri uses WebView2 (Windows) and WebKit (macOS/Linux). Complex math inputs, fonts, and keyboard shortcuts can behave slightly differently across platforms.
- **Extra packaging overhead:** Building, signing, and distributing installers for Windows/macOS/Linux adds maintenance work before you even know what features users want most.
- **PWA already installs on devices:** A modern PWA can be installed from Chrome/Edge/Safari on desktop and mobile with one click.

**Verdict — Agree with Tauri v2, but delay it:**
- Keep Tauri v2 in the plan for downloadable installers (Windows/macOS/Linux), because students *do* search for and trust real downloadable apps.
- **Adjustment to `plan.md`:** Ship the **PWA first** (Phase 2) to validate UX and math accuracy before investing time in Tauri packaging and code signing (Phase 4).

---

### 4. Custom Exact + Numeric Engine vs. Existing Libraries

**Argument against building math logic from scratch:**
- **Exact simplification is deceptively hard:** Turning `sqrt(12)` into `2√3`, rationalizing `1/√2` into `√2/2`, and recognizing exact trig outputs like `sin(45°) = √2/2` or `cos(120°) = -1/2` requires careful symbolic rules.
- **Numerical edge cases break student trust:** Naive Simpson's rule fails on discontinuous or rapidly oscillating integrals; naive Newton-Raphson diverges near flat slopes. One wrong answer on homework and a student switches back to a physical Casio forever.

**Verdict — Partially push back on "from scratch":**
- Keep your **custom parser + AST** in Rust (so you own Casio-style implicit multiplication and error messages).
- **Do not** reimplement low-level math primitives—use battle-tested crates (`dashu`, `num-rational`, `num-complex`, `nalgebra`).
- Build an **automated test suite of real Casio fx-991EX/CW test cases** (edge cases, singularities, overflow, domain errors, `S⇔D` conversions) from day one.

---

### 5. MathLive + KaTeX vs. Custom Input

**Argument against MathLive + KaTeX:**
- **Bundle weight & overlap:** Shipping both MathLive (for input) and KaTeX (for output) duplicates math rendering assets and CSS/fonts.
- **UX friction:** MathLive has its own opinions about cursor movement, selection, and virtual keyboards that can fight a custom Casio-style keypad and keyboard shortcuts.

**Verdict — Conditional agreement:**
- Test MathLive in a tiny 1-day prototype with your physical keyboard + on-screen buttons first.
- If it feels crisp and natural, keep it. If it fights your Casio-style navigation, fall back to a lightweight custom AST input editor and use **KaTeX** only for rendering.

---

## Summary of Verdict

| Decision | Still the Best Option? | Key Adjustment |
| :--- | :--- | :--- |
| Rust + WASM | **Yes** | Accept slightly slower Phase 1 for long-term accuracy & speed |
| 100% Client-Side | **Yes (Strongly)** | Keep zero-backend, offline-first design |
| Tauri v2 | **Yes** | Ship & validate the PWA first; package Tauri after MVP |
| Custom Parser + Crates | **Yes** | Add a strict Casio test-vector suite; never write raw numerical primitives from scratch |
| MathLive + KaTeX | **Maybe** | Run a 1-day prototype to verify cursor/keypad UX before committing |

---

## Part 2: Additional Math Modules to Consider

Below are modules beyond what is currently listed in [plan.md](plan.md), grouped by discipline so you can prioritize what makes this calculator genuinely indispensable for engineering students.

### A. Remaining Casio fx-991EX / CW Parity Features
- **Spreadsheet Mode:** Small grid (e.g., 5 columns × 45 rows) with formulas like `=SUM(A1:A10)`, `=MEAN(...)`, and cell references.
- **Inequality Solver:** Degree 2–4 polynomial inequalities (`ax² + bx + c > 0`, etc.) displayed with interval notation.
- **Ratio Mode:** Quick `A : B = X : D` solver.
- **Summation (`Σ`) & Product (`Π`):** Finite and numeric evaluation over integer indices.
- **Number Theory Basics:** `GCD`, `LCM`, Prime Factorization (`FACT` key), `nPr` / `nCr` with big-integer precision.
- **Sexagesimal / DMS (`° ' "`):** Degrees–Minutes–Seconds and time calculations (`2h 45m + 1h 30m`).
- **Engineering Notation (`ENG`):** Shifts exponents in multiples of 3 with SI prefixes (`p, n, μ, m, k, M, G, T`).

### B. Unit-Aware Arithmetic (Huge Upgrade Over Google & Casio)
- Instead of only a separate unit converter, let users type equations **with units attached**, e.g.:
  - `5 m/s * 12 s` → `60 m`
  - `12 V / 4.7 kΩ` → `2.553 mA`
  - `10 N * 2 m` → `20 J`
- Automatically catch mismatched dimensions (`5 m + 3 kg` → clear error message).

### C. Electrical & Electronics Engineering
- **AC Phasor & Impedance Helper:** Series/parallel `R`, `L`, `C` impedance at frequency `f`, resonant frequency, reactance `X_L`, `X_C`.
- **Decibel (`dB / dBm / dBW`) Calculator:** Voltage/power ratio conversions.
- **Voltage / Current Divider** quick templates.
- **Resistor Color Code & Standard E-Series** finder (nearest E12/E24 resistor value).
- **Fourier Series** numeric coefficient calculator (optional advanced mode).

### D. Higher Math & Numerical Methods
- **Eigenvalues & Eigenvectors** (2×2 and 3×3 matrices first, then general).
- **Matrix Decompositions:** `LU`, `QR`, `RREF` (row-echelon form—huge for linear algebra students).
- **ODE Solver:** 1st-order ODEs via RK4 (4th-order Runge-Kutta) returning a table of `(x, y)` values.
- **Non-linear System Solver:** 2-variable and 3-variable systems using Newton's method.
- **Root-Finding Step Table:** Show iteration steps for Bisection, Secant, and Newton-Raphson (students in Numerical Methods courses love this).

### E. Computer Science & Discrete Math
- **Signed Base-N & Two's Complement:** Toggle 8/16/32/64-bit signed/unsigned views.
- **Modular Arithmetic:** `a mod n`, modular exponentiation (`a^b mod n`), modular inverse.
- **IEEE-754 Float Visualizer:** Inspect sign, exponent, and mantissa bits for any decimal number.
- **Truth Table Generator & Karnaugh Map (K-map) Helper:** Parse boolean expressions like `(A & B) | !C` and output truth tables or simplified SOP/POS forms.

### F. Physics & Mechanical Engineering
- **Kinematics / Projectile Motion** formula solver (enter any 3 knowns, solve the rest).
- **Vector / Force Equilibrium Helper:** Resultant force & angle from multiple 2D/3D vectors.
- **Built-in Formula Sheet:** Searchable common engineering formulas that insert straight into the calculator with fillable variable slots.

### G. Visual & Differentiator Features (v2+)
- **2D Function Plotter:** Fast interactive graph for `f(x)`, intersections, zeros, and area under the curve.
- **Complex Plane (Argand Diagram):** Visual plot of `a + bi` and `r∠θ`.
- **Deterministic Step-by-Step Solutions:** Generated directly by your Rust engine (no AI, no internet needed) for:
  - Quadratic formula steps
  - Simultaneous equation elimination steps
  - Matrix determinant / cofactor expansion steps
  - Unit conversion / cancellation breakdowns

---

## Suggested Priority Order

1. **Must-Have (v1.0):** All Casio fx-991EX/CW parity features (Section A) + existing `plan.md` modes.
2. **High-Impact Differentiator (v1.1):** Unit-aware arithmetic (Section B) + `RREF` / step-by-step solvers (Sections D & G).
3. **Engineering Pack (v1.2+):** Electrical (Section C), CS/Discrete (Section E), Physics (Section F), and 2D Plotting (Section G).
