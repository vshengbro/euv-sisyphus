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

EuvSisyphus blends behavioral psychology, macroeconomic market cycles, and classical philosophy into a Steam-ready native Rust game powered by `euv`. Push the sculpted Fate Boulder across four atmospheric mountain zones (Tartarus Foothills, Scorched Ridge, Cloud Spire, Olympus Threshold) with stride-rhythm timing, stamina and grip management, Titan Surge overexertion, Desperate Catch rollbacks, live Long/Short market hedging, five switchable philosophical doctrines, ten paradox dilemmas, six Mythic Relics with seven emergent synergies, persistent atomic cross-platform saves, procedural VFX, and stereo synthesized audio.

```mermaid
flowchart LR
    App["src/app & src/web"] --> Scene["src/scene: fixed-step loop"]
    Scene --> Core["psychology · economy · philosophy"]
    Scene --> Save["src/persistence: atomic v2 store"]
    Scene --> UI["src/ui: monumental HUD & overlays"]
    Scene --> FX["src/vfx & src/audio"]
    UI --> Euv["euv runtime"]
```

---

## Quick Start

```sh
# Launch desktop window
cargo run --release

# Launch mobile portrait preview
cargo run --release -- --mobile

# Launch mobile landscape preview
cargo run --release -- --mobile-landscape

# Run headless verification, unit tests, and release stress benchmark gate
cargo run -- --headless
cargo test -- --test-threads=1
cargo test --release stress_ -- --test-threads=1 --nocapture
```

Prebuilt installers and packages for Windows, macOS, Linux, Android (`.apk`), iOS Simulator (`.app`), and WebAssembly are published on the [Releases](https://github.com/vshengbro/euv-sisyphus/releases) page.

---

## Workspace Architecture

| Path                     | Responsibility                                                                        |
| :----------------------- | :------------------------------------------------------------------------------------ |
| `src/app/`, `src/web/`   | Native, mobile bridge, and WebAssembly entrypoints with safe-area sync.               |
| `src/psychology/`        | 4 mountain zones, stride rhythm, stamina/grip, Titan Surge, and rollbacks.            |
| `src/economy/`           | Production factors, Long/Short market cycles, 6 relics, and 7 synergies.              |
| `src/philosophy/`        | 5 doctrines, 10 dilemmas, 12 achievements, codex quotes, and Eternal Return.          |
| `src/persistence/`       | Schema-v2 FNV-1a checksummed atomic saves, backup recovery, and settings.             |
| `src/ui/`                | 4-zone atmospheric vistas, sculpted boulders, Codex/Settings/Pause modals.            |
| `src/vfx/`, `src/audio/` | Zero-alloc particle/debris/lightning pools and stereo synthesized audio.              |
| `src/scene/`             | Fixed-step simulation loop, gesture/key routing, auto-save, and rendering.            |
| `scripts/ci/`            | Signed Android APK, iOS Simulator `.app`, and showcase artifact builders.             |
| `tests/`                 | Unit tests (`game`, `mechanics`, `economy`, `philosophy`, `persistence`) + `stress/`. |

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
