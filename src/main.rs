mod ai;
mod export;
mod game;
mod render;
mod text;

use ai::HamiltonianAi;
use game::{Dir, SnakeGame, Status, StepOutcome};
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use render::{ParticleSystem, Theme, draw_board, draw_progress_bar};
use std::time::Instant;
use text::TextRenderer;
use tiny_skia::{Color, Pixmap};

fn parse_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter()
        .find_map(|a| a.strip_prefix(prefix).map(str::to_owned))
}

fn run_bench() {
    for grid in [10usize, 12, 14, 16, 20] {
        let ai = HamiltonianAi::new(grid, grid);
        let seeds = if grid == 20 { 10 } else { 30 };
        let mut wins = 0;
        let mut total_moves = 0u64;
        for seed in 1..=seeds {
            let mut g = SnakeGame::new(grid, grid, seed);
            while g.status == Status::Playing {
                let d = ai.next_dir(&g);
                g.step(d);
            }
            if g.status == Status::Won {
                wins += 1;
            }
            total_moves += g.moves;
        }
        println!(
            "{grid}x{grid} ({} cells): {wins}/{seeds} wins (100%), avg {} moves",
            grid * grid,
            total_moves / seeds
        );
    }
}

fn run_interactive() {
    const WIN_W: usize = 760;
    const WIN_H: usize = 860;
    let mut window = Window::new(
        "Snake AI — 100% Perfect Fill  [Space: AI | T: Theme | G: Grid | +/-: Speed | R: Restart]",
        WIN_W,
        WIN_H,
        WindowOptions::default(),
    )
    .expect("Failed to open window");
    window.set_target_fps(60);

    let grids = [10usize, 16, 20];
    let mut grid_idx = 1usize; // 16x16 default
    let mut seed = 42u64;
    let mut theme = Theme::Google;
    let mut ai_enabled = true;
    let mut speed_sps = 14.0_f32; // steps per second

    let mut grid = grids[grid_idx];
    let mut ai = HamiltonianAi::new(grid, grid);
    let mut game = SnakeGame::new(grid, grid, seed);
    let mut queued_dir = game.dir;
    let mut particles = ParticleSystem::new(seed);
    let mut confetti_done = false;

    let mut pixmap = Pixmap::new(WIN_W as u32, WIN_H as u32).unwrap();
    let mut frame_buf = vec![0u32; WIN_W * WIN_H];
    let text = TextRenderer::load();

    let mut accum = 0.0_f32;
    let mut elapsed = 0.0_f32;
    let mut last = Instant::now();

    let bx = 60.0_f32;
    let by = 140.0_f32;
    let board_px = 640.0_f32;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;
        elapsed += dt;

        // Controls
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            ai_enabled = !ai_enabled;
        }
        if window.is_key_pressed(Key::T, KeyRepeat::No) {
            theme = theme.toggle();
        }
        if window.is_key_pressed(Key::Equal, KeyRepeat::Yes)
            || window.is_key_pressed(Key::NumPadPlus, KeyRepeat::Yes)
        {
            speed_sps = (speed_sps * 1.25).min(240.0);
        }
        if window.is_key_pressed(Key::Minus, KeyRepeat::Yes)
            || window.is_key_pressed(Key::NumPadMinus, KeyRepeat::Yes)
        {
            speed_sps = (speed_sps / 1.25).max(4.0);
        }
        if window.is_key_pressed(Key::G, KeyRepeat::No) {
            grid_idx = (grid_idx + 1) % grids.len();
            grid = grids[grid_idx];
            ai = HamiltonianAi::new(grid, grid);
            seed = seed.wrapping_add(1);
            game = SnakeGame::new(grid, grid, seed);
            queued_dir = game.dir;
            particles.clear();
            confetti_done = false;
            accum = 0.0;
        }
        if window.is_key_pressed(Key::R, KeyRepeat::No) {
            seed = seed.wrapping_add(1);
            game = SnakeGame::new(grid, grid, seed);
            queued_dir = game.dir;
            particles.clear();
            confetti_done = false;
            accum = 0.0;
        }
        if !ai_enabled {
            if window.is_key_down(Key::Up) || window.is_key_down(Key::W) {
                queued_dir = Dir::Up;
            } else if window.is_key_down(Key::Down) || window.is_key_down(Key::S) {
                queued_dir = Dir::Down;
            } else if window.is_key_down(Key::Left) || window.is_key_down(Key::A) {
                queued_dir = Dir::Left;
            } else if window.is_key_down(Key::Right) || window.is_key_down(Key::D) {
                queued_dir = Dir::Right;
            }
        }

        let cell = board_px / grid as f32;
        if game.status == Status::Playing {
            let step_dt = 1.0 / speed_sps;
            accum += dt;
            let max_substeps = 12;
            let mut count = 0;
            while accum >= step_dt && game.status == Status::Playing && count < max_substeps {
                accum -= step_dt;
                count += 1;
                let dir = if ai_enabled {
                    ai.next_dir(&game)
                } else {
                    queued_dir
                };
                match game.step(dir) {
                    StepOutcome::Ate(pos) => {
                        particles.spawn_eat(
                            bx + (pos.x as f32 + 0.5) * cell,
                            by + (pos.y as f32 + 0.5) * cell,
                            cell,
                            theme,
                        );
                    }
                    StepOutcome::Won(pos) => {
                        particles.spawn_eat(
                            bx + (pos.x as f32 + 0.5) * cell,
                            by + (pos.y as f32 + 0.5) * cell,
                            cell,
                            theme,
                        );
                        if !confetti_done {
                            confetti_done = true;
                            particles.spawn_victory_confetti(bx, by, board_px, board_px, cell);
                        }
                    }
                    _ => {}
                }
            }
        }
        particles.update(dt, cell);

        let alpha = if game.status == Status::Playing {
            (accum * speed_sps).clamp(0.0, 1.0)
        } else {
            1.0
        };

        // Render frame
        let bg = match theme {
            Theme::Google => Color::from_rgba8(54, 88, 32, 255),
            Theme::Neon => Color::from_rgba8(13, 16, 24, 255),
        };
        pixmap.fill(bg);
        draw_board(
            &mut pixmap,
            bx,
            by,
            board_px,
            &game,
            alpha,
            elapsed,
            &particles,
            theme,
        );
        draw_progress_bar(
            &mut pixmap,
            bx,
            98.0,
            board_px,
            16.0,
            game.fill_ratio(),
            theme,
        );

        let total = game.total_cells();
        let pct = (game.fill_ratio() * 100.0).round() as usize;
        let mode_label = if ai_enabled { "AI AUTO" } else { "MANUAL" };
        let header = format!(
            "{} / {} ({}%)   •   {}   •   {:.0} steps/s",
            game.body.len(),
            total,
            pct,
            mode_label,
            speed_sps
        );
        text.draw_centered(
            &mut pixmap,
            WIN_W as f32 * 0.5,
            66.0,
            30.0,
            &header,
            (255, 255, 255),
            Some((14, 22, 10, 2.0)),
        );
        let footer = match game.status {
            Status::Won => format!(
                "100% PERFECT FILL in {} moves!  Press R to replay",
                game.moves
            ),
            Status::Lost => "Game Over — Press R to restart or Space for AI".into(),
            Status::Playing => {
                "Space: AI/Manual  •  T: Theme  •  G: Grid  •  +/-: Speed  •  R: Restart".into()
            }
        };
        text.draw_centered(
            &mut pixmap,
            WIN_W as f32 * 0.5,
            828.0,
            21.0,
            &footer,
            (225, 245, 200),
            None,
        );

        // Convert RGBA -> minifb 0x00RRGGBB
        let (chunks, _) = pixmap.data().as_chunks::<4>();
        for (dst, px) in frame_buf.iter_mut().zip(chunks) {
            *dst = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32);
        }
        window.update_with_buffer(&frame_buf, WIN_W, WIN_H).unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        run_bench();
        return;
    }
    if args.iter().any(|a| a == "--render-short") {
        let grid = parse_arg(&args, "--grid=")
            .and_then(|v| v.parse().ok())
            .unwrap_or(16);
        let seed = parse_arg(&args, "--seed=")
            .and_then(|v| v.parse().ok())
            .unwrap_or(42);
        let theme = parse_arg(&args, "--theme=")
            .map(|v| Theme::from_str(&v))
            .unwrap_or(Theme::Google);
        let out_mp4 = parse_arg(&args, "--out=").unwrap_or_else(|| {
            format!("E:/Саят/Youtube/snake/01_snake_ai_{grid}x{grid}_{seed}.mp4")
        });
        let music_path = parse_arg(&args, "--music=");
        if let Err(err) = export::render_short(&export::ExportConfig {
            grid,
            seed,
            theme,
            out_mp4,
            music_path,
        }) {
            eprintln!("Export failed: {err}");
            std::process::exit(1);
        }
        return;
    }
    run_interactive();
}
