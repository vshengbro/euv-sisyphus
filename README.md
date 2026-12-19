# EuvSisyphus · 《西西弗斯账本》

A fast-paced, tactile **Psychology × Philosophy × Economics** flow-state game built natively in pure Rust with the [`euv`](../euv) cross-platform UI & rendering engine.

## Core Pillars

- **Behavioral Psychology (`src/psychology/`)**: Csikszentmihalyi 2.0x Golden Flow channel, pseudo-random distribution (PRD) variable-ratio critical resonance, Prospect Theory push-your-luck altitude leverage (`1.0x`–`7.5x` vs. entropy collapse above `50%`), and Zeigarnik progress milestones.
- **Macroeconomics & Compound Flywheel (`src/economy/`)**: Four diminishing-marginal-return production factors (`Labor`, `Capital`, `Credit`, `Algorithm`), continuous compound interest on liquid Essence, and a live Ornstein-Uhlenbeck macroeconomic Essence Index (`Boom`, `Bubble`, `Panic`, `Depression`) for buy-low / sell-high shard arbitrage.
- **Philosophy & Eternal Recurrence (`src/philosophy/`)**: Live-switchable schools (`Stoicism`, `Hedonism`, `Utilitarianism`, `Existentialism`), periodic classical paradox cards (`Trolley`, `Epicurus`, `Stoic Control`, `Nietzsche`, `Pascal's Wager`, `Zhuangzi`), and permanent Insight ascension multipliers.
- **Artisanal Safe-Area & Mobile Craftsmanship (`src/ui/`, `src/vfx/`, `src/audio/`, `src/web/`)**:
  - Live `SafeAreaInsets` adaptation across hardware notches, Dynamic Island, landscape cutouts, and home indicators (`Desktop`, `MobilePortrait`, and `MobileLandscape` topologies).
  - Pre-baked `64x64` `2x2`-supersampled SDF medallion & vector HUD icon atlas, 24-facet round-brilliant Fate Crystal with 60-tick horological guilloché bezel, double-bezel filigree glass panels, lightning/homing-orb VFX, and real-time stereo FM + Schroeder reverb procedural audio.
  - Zero-JS WebAssembly browser target (`wasm32-unknown-unknown`) packaged via `euv build --target web`.

## Running Locally

```bash
# Launch desktop window (1360x820)
cargo run --release

# Launch mobile portrait preview (390x844 with simulated Dynamic Island & home bar safe insets)
cargo run --release -- --mobile

# Launch mobile landscape preview (844x390 with simulated side cutouts & home bar safe insets)
cargo run --release -- --mobile-landscape

# Run headless render & simulation verification
cargo run -- --headless
cargo test
```
