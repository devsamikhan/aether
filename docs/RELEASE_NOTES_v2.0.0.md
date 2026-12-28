# AETHER Release Notes (superseded version labels — current release: v1.1.0)

> **Correction:** there was never a 2.0.0/LTS Cargo release. The current version is **1.1.0** (`Cargo.toml` is the version of record); this file's name is retained only so existing links keep working. See `../CHANGELOG.md` and `../RELEASE_NOTES.md`.

AETHER is a programming language implemented in Rust that combines Python-like ease, a built-in AI stack, single-binary packaging, and verifiable agent security (AgentGuard, flight recorder, SARIF taint analysis).

---

## Key Features

### 1. Performance (corrected)

An earlier version of these notes claimed AETHER outperformed C++ `-O3`
(2.0–2.1x) and Python (33x). **Those claims are withdrawn**: the workloads
were not equivalent (one producer fiber vs an OS-thread/semaphore loop;
native parallel Rust kernel vs single-threaded scalar C++; Python extrapolated
from 1M of 10M elements). Native Rust kernels are fast; general VM code is
comparable to or slower than CPython. See the README "Performance" section
for the full explanation and benchmark methodology.

### 2. 100+ Example Projects Suite
* Exactly 100 runnable, fully asserted applications in `100+ Projects/` covering 10 domains:
  * Quantum Computing (10 projects)
  * Multiverse Branching (10 projects)
  * AI & Machine Learning (10 projects)
  * BCI & Spatial Computing (10 projects)
  * High-Performance Databases (10 projects)
  * OS Kernels & Schedulers (10 projects)
  * Games & 3D Graphics (10 projects)
  * Web & API Microservices (10 projects)
  * Developer Toolchain (10 projects)
  * Science & Physics Simulators (10 projects)
* Run the suite locally with `python "100+ Projects/run_projects.py"`; timings vary by machine.

### 3. Python-Grade Documentation Portal
* Live interactive web application at [`https://devsamikhan.github.io/aether/docs/`](https://devsamikhan.github.io/aether/docs/).
* Basics-first pedagogical progression: Variables ➔ Operators ➔ Collections ➔ Control Flow ➔ Functions ➔ OOP ➔ Concurrency ➔ SIMD ➔ Quantum.
* Full Standard Library API reference (`std::core`, `std::math`, `std::string`, `std::io`, `std::json`, `std::sys`, `std::crypto`, `std::compute`).
* Instant keyboard search (`Ctrl+K` or `/`) and one-click code copy.

### 4. Interactive Web Playground with Shareable URLs
* Online browser sandbox at [`https://devsamikhan.github.io/aether/playground/`](https://devsamikhan.github.io/aether/playground/).
* Starts with gentle Hello World & Math, progressing up to concurrency and quantum.
* Shareable code snippets via URL hash (`#code=...`).

### 5. Official VS Code Extension
* Located in `editors/vscode/` with TextMate syntax grammar, smart code snippets, and auto-closing brackets.

### 6. Modern "Æ" Monogram Brand Identity
* High-definition vector SVG and multi-resolution PNG/ICO logos.

---

## 📦 Installation

### Windows (PowerShell)
```powershell
irm https://raw.githubusercontent.com/devsamikhan/aether/main/install.ps1 | iex
```

### Linux & macOS (Bash)
```bash
curl -fsSL https://raw.githubusercontent.com/devsamikhan/aether/main/install.sh | bash
```

### Verify Toolchain
```bash
aether doctor
```

---

## 👥 Community & Contributions
Thank you to all contributors and researchers across the globe exploring the frontiers of post-quantum computing, intent contracts, and systems engineering!
