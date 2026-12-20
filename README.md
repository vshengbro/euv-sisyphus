<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="EuvSisyphus logo" height="140">

# EuvSisyphus

**Psychology, economics, and philosophy flow-state game in pure Rust with Euv**

_Tactile risk-reward loop · Live macroeconomic chart · Desktop, mobile, and WebAssembly_

[![CI Status](https://img.shields.io/github/actions/workflow/status/vshengbro/euv-sisyphus/rust.yml?style=flat-square&label=CI)](https://github.com/vshengbro/euv-sisyphus/actions)
[![Release](https://img.shields.io/github/v/release/vshengbro/euv-sisyphus?style=flat-square)](https://github.com/vshengbro/euv-sisyphus/releases)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Live Web Demo](https://vshengbro.github.io/euv-sisyphus/) · [Releases](https://github.com/vshengbro/euv-sisyphus/releases) · [Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture)

</div>

---

## Overview

EuvSisyphus blends behavioral psychology, macroeconomic market cycles, and classical philosophical schools into a tactile native Rust game powered by `euv`. It adapts across desktop, mobile portrait, mobile landscape, and WebAssembly browsers with live safe-area inset handling, swipe tab navigation, crisp pixel-aligned waveform charts, procedural VFX, and stereo synthesized audio.

```mermaid
flowchart LR
    App["src/app & src/web"] --> Scene["src/scene: fixed-step loop"]
    Scene --> Core["psychology · economy · philosophy"]
    Scene --> UI["src/ui: safe-area HUD & chart"]
    Scene --> FX["src/vfx & src/audio"]
    UI --> Euv["euv runtime"]
```

---

## Quick Start

Ensure the `euv` workspace is checked out alongside this repository at `../euv`.

```sh
# Launch desktop window
cargo run --release

# Launch mobile portrait preview
cargo run --release -- --mobile

# Launch mobile landscape preview
cargo run --release -- --mobile-landscape

# Run headless verification and tests
cargo run -- --headless
cargo test -- --test-threads=1
```

Prebuilt installers and packages for Windows, macOS, Linux, Android (`.apk`), iOS Simulator (`.app`), and WebAssembly are published on the [Releases](https://github.com/vshengbro/euv-sisyphus/releases) page.

---

## Workspace Architecture

| Path                     | Responsibility                                                               |
| :----------------------- | :--------------------------------------------------------------------------- |
| `src/app/`, `src/web/`   | Native, mobile bridge, and WebAssembly entrypoints with safe-area sync.      |
| `src/psychology/`        | Flow-state pacing, resonance crits, risk-reward altitude, and milestones.    |
| `src/economy/`           | Production factors, compounding balance, and market index cycles.            |
| `src/philosophy/`        | Switchable schools, classical paradox dilemmas, and ascension multipliers.   |
| `src/ui/`                | Safe-area responsive layout, icon atlas, pixel-snapped chart, and swipe HUD. |
| `src/vfx/`, `src/audio/` | Procedural particles, flashes, and stereo synthesized audio.                 |
| `src/scene/`             | Simulation loop, gesture/click routing, and frame snapshot rendering.        |
| `scripts/ci/`            | Signed Android APK and iOS Simulator `.app` bundle builders.                 |
| `tests/`                 | Simulation, economy, layout, and regression test suites.                     |

---

## Documentation

- [Live WebAssembly Build](https://vshengbro.github.io/euv-sisyphus/)
- [Multi-Platform Releases](https://github.com/vshengbro/euv-sisyphus/releases)
- [GitHub Actions Workflows](https://github.com/vshengbro/euv-sisyphus/actions)

---

## Contributing

https://github.com/vshengbro/euv-sisyphus/pulls

---

## License

MIT — see [LICENSE](./LICENSE).

---

## Contact

Maintained by [vshengbro](https://github.com/vshengbro).
