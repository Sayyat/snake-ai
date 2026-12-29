# Snake AI — 100% Perfect Fill

A silky-smooth 60fps Snake game and 100%-win-rate **Shortcut-Taking Hamiltonian Cycle AI** written in Rust (`tiny-skia` + `minifb`), with a built-in direct `1080×1920 @ 60fps` MP4 + synthesized ASMR SFX exporter.

## Features
- **100% Win Rate AI (`src/ai.rs`):** Maintains a strict cyclic-order invariant along a Hamiltonian cycle while taking safe shortcuts straight toward apples (130/130 wins across `10×10`–`20×20` benchmarks).
- **Smooth 60fps Vector Renderer (`src/render.rs`):** Sub-cell continuous tube interpolation, apple-tracking eyes, proximity tongue flick, glossy apples, eat bursts, victory confetti, and two built-in themes (**Google Classic** & **Dark Neon**).
- **Direct Video Exporter (`src/export.rs`):** Pipes `1080×1920 @ 60fps` frames directly to `ffmpeg` with Hook-First dynamic time-warping and rising-pitch synthesized ASMR pop SFX.

## Usage
```bash
# Play / watch live AI interactively
cargo run --release

# Benchmark 100% win rate across 10x10..20x20 grids
cargo run --release -- --bench

# Export a 1080x1920 @ 60fps Hook-First Short directly to MP4
cargo run --release -- --render-short --grid=12 --seed=42 --theme=google --out=snake_short.mp4
```

### Interactive Controls
- `Space` — Toggle AI Autopilot / Manual control (`WASD` or Arrow keys)
- `T` — Switch theme (`Google Classic` / `Dark Neon`)
- `G` — Cycle grid size (`10×10`, `12×12`, `16×16`, `20×20`)
- `+` / `-` — Adjust AI speed (`4`–`240` steps/sec)
- `R` — Restart with a new random seed
