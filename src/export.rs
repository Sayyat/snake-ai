use crate::ai::HamiltonianAi;
use crate::game::{Pos, SnakeGame, Status, StepOutcome};
use crate::render::{ParticleSystem, Theme, draw_board, draw_progress_bar};
use crate::text::TextRenderer;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

pub struct ExportConfig {
    pub grid: usize,
    pub seed: u64,
    pub theme: Theme,
    pub out_mp4: String,
    pub music_path: Option<String>,
}

struct RecordedRun {
    states: Vec<SnakeGame>,
    eat_steps: Vec<(usize, Pos, usize)>, // (step_index, apple_pos, new_len)
}

fn simulate_full_run(grid: usize, seed: u64) -> RecordedRun {
    let ai = HamiltonianAi::new(grid, grid);
    let mut game = SnakeGame::new(grid, grid, seed);
    let mut states = Vec::with_capacity(6000);
    let mut eat_steps = Vec::with_capacity(grid * grid);
    states.push(game.clone());

    let limit = (grid * grid * grid * grid) as u64;
    while game.status == Status::Playing && game.moves < limit {
        let dir = ai.next_dir(&game);
        let outcome = game.step(dir);
        let step_idx = states.len();
        states.push(game.clone());
        match outcome {
            StepOutcome::Ate(pos) | StepOutcome::Won(pos) => {
                eat_steps.push((step_idx, pos, game.body.len()));
            }
            StepOutcome::Died => panic!("AI unexpectedly died on {grid}x{grid} seed={seed}"),
            StepOutcome::Moved => {}
        }
    }
    assert_eq!(game.status, Status::Won, "Run did not reach 100% fill!");
    RecordedRun { states, eat_steps }
}

fn fill_bg(pixmap: &mut Pixmap, theme: Theme) {
    let bg = match theme {
        Theme::Google => Color::from_rgba8(44, 74, 26, 255),
        Theme::Neon => Color::from_rgba8(13, 16, 24, 255),
    };
    pixmap.fill(bg);
    // Subtle darker top and bottom bands for crisp headline & CTA contrast
    let band = match theme {
        Theme::Google => Color::from_rgba8(32, 56, 19, 175),
        Theme::Neon => Color::from_rgba8(8, 10, 16, 190),
    };
    let mut paint = Paint::default();
    paint.set_color(band);
    if let Some(r) = Rect::from_xywh(0.0, 0.0, 1080.0, 415.0) {
        pixmap.fill_rect(r, &paint, Transform::identity(), None);
    }
    if let Some(r) = Rect::from_xywh(0.0, 1435.0, 1080.0, 485.0) {
        pixmap.fill_rect(r, &paint, Transform::identity(), None);
    }
}

fn draw_card(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, fill: Color, border: Color) {
    let mut p = Paint::default();
    p.set_color(border);
    if let Some(r) = Rect::from_xywh(x - 3.0, y - 3.0, w + 6.0, h + 6.0) {
        pixmap.fill_rect(r, &p, Transform::identity(), None);
    }
    p.set_color(fill);
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pixmap.fill_rect(r, &p, Transform::identity(), None);
    }
}

/// Synthesizes crisp 48kHz stereo WAV with rising-pitch ASMR apple pops + victory chord!
fn write_sfx_wav(
    path: &Path,
    total_dur: f32,
    eat_events: &[(f32, f32)], // (time_s, progress 0.0..1.0)
    win_time: f32,
) -> std::io::Result<()> {
    let sr = 48_000usize;
    let total_samples = (sr as f32 * total_dur).ceil() as usize;
    let mut buf = vec![0.0_f32; total_samples];

    // Pentatonic-harmonic climbing frequency scale for hypnotic ASMR pops
    let add_pop = |buf: &mut [f32], t_sec: f32, freq: f32, amp: f32, dur_s: f32| {
        let start = (t_sec * sr as f32) as usize;
        let len = (dur_s * sr as f32) as usize;
        for k in 0..len {
            let idx = start + k;
            if idx >= buf.len() {
                break;
            }
            let dt = k as f32 / sr as f32;
            let env = (1.0 - (-dt * 420.0).exp()) * (-dt / (dur_s * 0.36)).exp();
            // Slight upward pitch chirp gives a super juicy "bloop/pop" feel!
            let f = freq * (1.0 + 0.14 * (1.0 - (-dt * 65.0).exp()));
            let phase = std::f32::consts::TAU * f * dt;
            let tone = 0.78 * phase.sin() + 0.22 * (phase * 2.0).sin() * (-dt * 24.0).exp();
            buf[idx] += amp * env * tone;
        }
    };

    let mut last_pop_t = -1.0_f32;
    for &(t_sec, prog) in eat_events {
        // Space rapid mid-run hyper-speed pops cleanly (~55ms min gap) so audio stays musical & crisp!
        let min_gap = if prog > 0.92 { 0.03 } else { 0.055 };
        if t_sec - last_pop_t < min_gap {
            continue;
        }
        last_pop_t = t_sec;
        // Climb smoothly from C4 (261.6 Hz) -> C6 (1046.5 Hz) across the fill,
        // with extra shimmer on the final 10 apples!
        let semitones = (prog * 24.0).round();
        let freq = 261.63 * 2.0_f32.powf(semitones / 12.0);
        let amp = if prog > 0.93 { 0.42 } else { 0.28 };
        let dur = if prog > 0.93 { 0.15 } else { 0.095 };
        add_pop(&mut buf, t_sec, freq, amp, dur);
    }

    // Lush celebratory major-9 victory chord right on 100% completion!
    for (idx, freq) in [523.25_f32, 659.25, 783.99, 1046.50, 1174.66]
        .iter()
        .enumerate()
    {
        add_pop(&mut buf, win_time + idx as f32 * 0.035, *freq, 0.24, 0.95);
    }

    // Write 16-bit stereo PCM WAV
    let mut f = BufWriter::new(File::create(path)?);
    let data_bytes = (total_samples * 4) as u32;
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data_bytes).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?; // PCM
    f.write_all(&2u16.to_le_bytes())?; // stereo
    f.write_all(&(sr as u32).to_le_bytes())?;
    f.write_all(&(sr as u32 * 4).to_le_bytes())?;
    f.write_all(&4u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data_bytes.to_le_bytes())?;
    for v in buf {
        let clamped = (v.tanh() * 0.94 * 32767.0) as i16;
        let b = clamped.to_le_bytes();
        f.write_all(&b)?;
        f.write_all(&b)?;
    }
    f.flush()?;
    Ok(())
}

/// Renders a zero-freeze, Hook-First 1080x1920 @ 60fps Viral Short directly into an MP4 file!
pub fn render_short(cfg: &ExportConfig) -> Result<(), String> {
    let t_start = std::time::Instant::now();
    let run = simulate_full_run(cfg.grid, cfg.seed);
    let total_cells = cfg.grid * cfg.grid;
    let total_steps = run.states.len() - 1;
    println!(
        "[SNAKE] Simulated {}x{} ({} cells) seed={} -> 100% WIN in {} moves ({} apples)!",
        cfg.grid,
        cfg.grid,
        total_cells,
        cfg.seed,
        total_steps,
        run.eat_steps.len()
    );

    // Find key milestones in step space:
    // - Cold-open hook window: starts at ~93.5% filled (instant hypnotic tight squeeze at 0.00s!)
    // - Finale slow-down start: final 10 apples (dramatic deceleration to 100%!)
    let hook_target_len = (total_cells as f32 * 0.935).round() as usize;
    let finale_target_len = total_cells.saturating_sub(10);

    let hook_start_step = run
        .eat_steps
        .iter()
        .find(|&&(_, _, len)| len >= hook_target_len)
        .map_or(total_steps * 85 / 100, |&(s, _, _)| s);
    let finale_start_step = run
        .eat_steps
        .iter()
        .find(|&&(_, _, len)| len >= finale_target_len)
        .map_or(total_steps * 90 / 100, |&(s, _, _)| s);

    // Timeline design (zero static freeze! ~31.5s @ 60fps):
    //   [0.00s .. 2.00s]  Segment A: LIVE CLIMAX COLD OPEN (93.5% -> ~96% tight squeeze!)
    //   [2.00s .. 22.80s] Segment B: FULL ACCELERATING RUN (step 0 -> finale_start_step)
    //   [22.80s .. 28.60s] Segment C: DRAMATIC SLOW-DOWN FINALE (finale_start_step -> total_steps)
    //   [28.60s .. 31.40s] Segment D: 100% PERFECT CONFETTI HOLD & CTA
    let fps = 60.0_f32;
    let t_hook_end = 2.00_f32;
    let t_main_end = 22.80_f32;
    let t_win = 28.60_f32;
    let t_total = 31.40_f32;
    let total_frames = (t_total * fps).round() as usize;

    let hook_steps_span = ((total_steps - hook_start_step) as f32 * 0.36).clamp(24.0, 52.0);
    let main_steps_span = finale_start_step as f32;
    let finale_steps_span = (total_steps - finale_start_step).max(1) as f32;

    // Build smooth continuous frame -> float step mapping + collect exact audio pop timestamps!
    let mut frame_steps: Vec<(f32, bool)> = Vec::with_capacity(total_frames);
    let mut eat_audio: Vec<(f32, f32)> = Vec::new();
    let mut prev_step_floor: Option<usize> = None;

    // Fast lookup table: step_idx -> (apple_pos, new_len)
    let mut eat_at_step: Vec<Option<(Pos, usize)>> = vec![None; run.states.len()];
    for &(s, pos, len) in &run.eat_steps {
        eat_at_step[s] = Some((pos, len));
    }

    for frame in 0..total_frames {
        let t = frame as f32 / fps;
        let (fstep, is_hook) = if t < t_hook_end {
            let u = t / t_hook_end;
            (hook_start_step as f32 + u * hook_steps_span, true)
        } else if t < t_main_end {
            // Smooth S-curve / power warp: readable early (0..25%), fast exhilarating mid-run!
            let u = (t - t_hook_end) / (t_main_end - t_hook_end);
            // Integrates cleanly from gentle speed at u=0 up to brisk speed at u=1
            let warped = 0.14 * u + 0.86 * u.powf(1.65);
            (warped * main_steps_span, false)
        } else if t < t_win {
            // Smooth deceleration into the final apple (fast -> dramatic slow squeeze!)
            let u = (t - t_main_end) / (t_win - t_main_end);
            let eased = 1.0 - (1.0 - u).powf(1.55);
            (finale_start_step as f32 + eased * finale_steps_span, false)
        } else {
            (total_steps as f32, false)
        };

        let fstep = fstep.clamp(0.0, total_steps as f32);
        let cur_floor = fstep.floor() as usize;

        // Detect apple eats crossed during this frame (skip jump cut at hook->main boundary)
        if let Some(prev) = prev_step_floor
            && cur_floor > prev
            && cur_floor - prev < 80
        {
            for &(_, len) in eat_at_step[(prev + 1)..=cur_floor].iter().flatten() {
                eat_audio.push((t, len as f32 / total_cells as f32));
            }
        }
        prev_step_floor = Some(cur_floor);
        frame_steps.push((fstep, is_hook));
    }

    // Prepare output paths
    let out_path = Path::new(&cfg.out_mp4);
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp_video = out_path.with_extension("raw_vid.mp4");
    let tmp_sfx = out_path.with_extension("sfx.wav");
    write_sfx_wav(&tmp_sfx, t_total, &eat_audio, t_win).map_err(|e| e.to_string())?;

    // Pipe 1080x1920 RGBA frames directly into ffmpeg (100% deterministic, zero screen-capture bugs!)
    let mut child = Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            "1080x1920",
            "-r",
            "60",
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-preset",
            "medium",
            "-crf",
            "17",
            "-pix_fmt",
            "yuv420p",
            "-an",
        ])
        .arg(&tmp_video)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

    let mut stdin = BufWriter::with_capacity(1080 * 1920 * 4, child.stdin.take().unwrap());
    let mut pixmap = Pixmap::new(1080, 1920).unwrap();
    let text = TextRenderer::load();
    let mut particles = ParticleSystem::new(cfg.seed);
    let mut confetti_spawned = false;

    let bx = 60.0_f32;
    let by = 456.0_f32;
    let board_px = 960.0_f32;
    let cell = board_px / cfg.grid as f32;
    let mut prev_floor_vis: Option<usize> = None;

    for (frame, &(fstep, is_hook)) in frame_steps.iter().enumerate() {
        let t = frame as f32 / fps;
        let idx = (fstep.floor() as usize).min(total_steps);
        let alpha = if idx == total_steps {
            1.0
        } else {
            fstep - fstep.floor()
        };

        // Reset particles cleanly on the hook -> main cut
        if let Some(prev) = prev_floor_vis {
            if idx < prev {
                particles.clear();
            } else if idx > prev && idx - prev < 50 {
                for &(pos, _) in eat_at_step[(prev + 1)..=idx].iter().flatten() {
                    let px = bx + (pos.x as f32 + 0.5) * cell;
                    let py = by + (pos.y as f32 + 0.5) * cell;
                    particles.spawn_eat(px, py, cell, cfg.theme);
                }
            }
        }
        prev_floor_vis = Some(idx);

        if t >= t_win && !confetti_spawned {
            confetti_spawned = true;
            particles.spawn_victory_confetti(bx, by, board_px, board_px, cell);
        }
        particles.update(1.0 / fps, cell);

        let state = &run.states[idx];
        fill_bg(&mut pixmap, cfg.theme);
        draw_board(
            &mut pixmap,
            bx,
            by,
            board_px,
            state,
            alpha,
            t,
            &particles,
            cfg.theme,
        );

        // Live progress bar right above the board (y=398..420)
        let fill = state.body.len() as f32 / total_cells as f32;
        draw_progress_bar(&mut pixmap, 60.0, 396.0, 960.0, 22.0, fill, cfg.theme);

        // Crisp live counter right above the progress bar
        let pct = (fill * 100.0).round() as usize;
        let counter_str = format!("{} / {}  CELLS   ({}%)", state.body.len(), total_cells, pct);
        text.draw_centered(
            &mut pixmap,
            540.0,
            372.0,
            38.0,
            &counter_str,
            (255, 255, 255),
            Some((18, 28, 14, 2.5)),
        );

        // Top Headlines (y=165..295 — crisp, bold, zero jargon!)
        if is_hook {
            text.draw_centered(
                &mut pixmap,
                540.0,
                220.0,
                76.0,
                "Can an AI beat Snake?",
                (255, 255, 255),
                Some((12, 20, 10, 4.0)),
            );
            text.draw_centered(
                &mut pixmap,
                540.0,
                292.0,
                44.0,
                "100% FULL SCREEN?!",
                (255, 228, 92),
                Some((12, 20, 10, 3.0)),
            );
        } else if t < t_main_end {
            text.draw_centered(
                &mut pixmap,
                540.0,
                222.0,
                74.0,
                "AI vs SNAKE",
                (255, 255, 255),
                Some((12, 20, 10, 4.0)),
            );
            text.draw_centered(
                &mut pixmap,
                540.0,
                288.0,
                38.0,
                "NO DEATHS  •  PERFECT FILL",
                (212, 245, 168),
                Some((12, 20, 10, 2.5)),
            );
        } else if t < t_win {
            text.draw_centered(
                &mut pixmap,
                540.0,
                222.0,
                74.0,
                "FINAL 10 APPLES!",
                (255, 228, 92),
                Some((12, 20, 10, 4.0)),
            );
            text.draw_centered(
                &mut pixmap,
                540.0,
                288.0,
                38.0,
                "ONE MISTAKE = GAME OVER",
                (255, 130, 110),
                Some((12, 20, 10, 2.5)),
            );
        } else {
            text.draw_centered(
                &mut pixmap,
                540.0,
                222.0,
                82.0,
                "100% PERFECT!",
                (255, 228, 92),
                Some((12, 20, 10, 4.5)),
            );
            let sub = format!("{} MOVES  •  0 MISTAKES", total_steps);
            text.draw_centered(
                &mut pixmap,
                540.0,
                290.0,
                38.0,
                &sub,
                (172, 255, 152),
                Some((12, 20, 10, 2.5)),
            );
        }

        // Bottom Safe-Zone Banner / CTA (y=1460..1575 — 100% ABOVE Shorts & Reels bottom UI!)
        let (card_fill, card_border) = match cfg.theme {
            Theme::Google => (
                Color::from_rgba8(30, 52, 18, 235),
                Color::from_rgba8(138, 224, 72, 255),
            ),
            Theme::Neon => (
                Color::from_rgba8(20, 24, 38, 235),
                Color::from_rgba8(72, 224, 255, 255),
            ),
        };
        if t < t_win {
            draw_card(
                &mut pixmap,
                80.0,
                1468.0,
                920.0,
                82.0,
                card_fill,
                card_border,
            );
            let bottom_msg = if is_hook {
                "Watch from 0% to 100%..."
            } else if t < 12.0 {
                "Smart AI taking safe shortcuts"
            } else if t < t_main_end {
                "Wait for the final 10 apples..."
            } else {
                "Almost every square filled!"
            };
            text.draw_centered(
                &mut pixmap,
                540.0,
                1522.0,
                38.0,
                bottom_msg,
                (255, 236, 130),
                Some((10, 16, 8, 2.0)),
            );
        } else {
            draw_card(
                &mut pixmap,
                68.0,
                1456.0,
                944.0,
                122.0,
                card_fill,
                Color::from_rgba8(255, 214, 68, 255),
            );
            text.draw_centered(
                &mut pixmap,
                540.0,
                1506.0,
                40.0,
                "COULD YOU BEAT THIS AI?",
                (255, 228, 92),
                Some((10, 16, 8, 2.5)),
            );
            text.draw_centered(
                &mut pixmap,
                540.0,
                1556.0,
                32.0,
                "Comment your Snake record!  •  @sayatlabs",
                (255, 255, 255),
                Some((10, 16, 8, 2.0)),
            );
        }

        // tiny-skia Pixmap stores RGBA bytes directly matching `-pix_fmt rgba`
        stdin
            .write_all(pixmap.data())
            .map_err(|e| format!("Pipe write failed at frame {frame}: {e}"))?;
    }
    stdin.flush().map_err(|e| e.to_string())?;
    drop(stdin);

    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("ffmpeg video encode failed: {status}"));
    }

    // Mux crisp audio (optional energetic music bed + synthesized ASMR bite SFX)
    let mux_status = if let Some(music) = &cfg.music_path
        && Path::new(music).exists()
    {
        let filter = format!(
            "[1:a]volume=0.34,afade=t=in:st=0:d=0.15,afade=t=out:st={:.2}:d=1.6[m];\
             [2:a]volume=0.95[s];\
             [m][s]amix=inputs=2:duration=first:normalize=0,alimiter=limit=0.95[a]",
            t_total - 1.6
        );
        Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-i"])
            .arg(&tmp_video)
            .args([
                "-ss",
                "23.0",
                "-t",
                &format!("{t_total:.3}"),
                "-i",
                music,
                "-i",
            ])
            .arg(&tmp_sfx)
            .args([
                "-filter_complex",
                &filter,
                "-map",
                "0:v:0",
                "-map",
                "[a]",
                "-c:v",
                "copy",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-movflags",
                "+faststart",
                "-shortest",
            ])
            .arg(out_path)
            .status()
            .map_err(|e| e.to_string())?
    } else {
        Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-i"])
            .arg(&tmp_video)
            .arg("-i")
            .arg(&tmp_sfx)
            .args([
                "-map",
                "0:v:0",
                "-map",
                "1:a:0",
                "-c:v",
                "copy",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-movflags",
                "+faststart",
                "-shortest",
            ])
            .arg(out_path)
            .status()
            .map_err(|e| e.to_string())?
    };

    let _ = std::fs::remove_file(&tmp_video);
    let _ = std::fs::remove_file(&tmp_sfx);

    if !mux_status.success() {
        return Err(format!("ffmpeg audio mux failed: {mux_status}"));
    }
    let mb = std::fs::metadata(out_path).map_or(0.0, |m| m.len() as f64 / 1e6);
    println!(
        "[DONE] Rendered {} ({:.2} MB, {:.1}s @ 60fps in {:.1}s)",
        cfg.out_mp4,
        mb,
        t_total,
        t_start.elapsed().as_secs_f32()
    );
    Ok(())
}
