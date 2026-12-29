# Snake AI — 100% Perfect Fill

A silky-smooth 60fps Snake game and **100%-win-rate Shortcut-Taking Hamiltonian Cycle AI** written in pure Rust (`tiny-skia` + `minifb`), with a built-in direct `1080×1920 @ 60fps` MP4 + synthesized rising-pitch ASMR SFX exporter.

Built for [**Sayat Labs**](https://www.youtube.com/@sayatlabs).

## Features
- **100% Win Rate AI (`src/ai.rs`):** Maintains a strict cyclic-order invariant along a Hamiltonian cycle while taking safe shortcuts straight toward apples — never traps itself.
- **Smooth 60fps Vector Renderer (`src/render.rs`):** Sub-cell continuous tube interpolation, apple-tracking eyes, proximity forked-tongue flick, glossy 3D apples, eat bursts, rainbow victory confetti, and two built-in themes (**Google Classic** & **Dark Neon**).
- **Direct Video Exporter (`src/export.rs`):** Pipes `1080×1920 @ 60fps` frames straight to `ffmpeg` with Hook-First dynamic time-warping and synthesized 48kHz stereo rising-pitch ASMR pops.

## Benchmark (`cargo run --release -- --bench`)

| Grid | Cells | Seeds Tested | Perfect Fills (100%) | Avg Moves |
|---|---|---|---|---|
| `10×10` | `100` | `30` | **30 / 30 (100%)** | `2,089` |
| `12×12` | `144` | `30` | **30 / 30 (100%)** | `4,488` |
| `14×14` | `196` | `30` | **30 / 30 (100%)** | `8,686` |
| `16×16` | `256` | `30` | **30 / 30 (100%)** | `15,051` |
| `20×20` | `400` | `10` | **10 / 10 (100%)** | `36,592` |

## Usage
```bash
# Play or watch live AI interactively
cargo run --release

# Benchmark 100% win rate across 10x10..20x20 grids
cargo run --release -- --bench

# Export a 1080x1920 @ 60fps Hook-First Short directly to MP4 (requires ffmpeg in PATH)
cargo run --release -- --render-short --grid=12 --seed=42 --theme=google --out=snake_short.mp4
```

### Interactive Controls
- `Space` — Toggle AI Autopilot / Manual control (`WASD` or Arrow keys)
- `T` — Switch theme (`Google Classic` / `Dark Neon`)
- `G` — Cycle grid size (`10×10`, `12×12`, `16×16`, `20×20`)
- `+` / `-` — Adjust AI speed (`4`–`240` steps/sec)
- `R` — Restart with a new random seed

## License
[MIT](LICENSE)
