use crate::game::{Pos, SnakeGame, Status};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Google,
    Neon,
}

impl Theme {
    pub fn toggle(self) -> Self {
        match self {
            Self::Google => Self::Neon,
            Self::Neon => Self::Google,
        }
    }

    pub fn from_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("neon") || s.eq_ignore_ascii_case("dark") {
            Self::Neon
        } else {
            Self::Google
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: (u8, u8, u8),
}

pub struct ParticleSystem {
    pub items: Vec<Particle>,
    rng: fastrand::Rng,
}

impl ParticleSystem {
    pub fn new(seed: u64) -> Self {
        Self {
            items: Vec::with_capacity(256),
            rng: fastrand::Rng::with_seed(seed ^ 0x9E37_79B9_7F4A_7C15),
        }
    }

    pub fn spawn_eat(&mut self, cx: f32, cy: f32, cell: f32, theme: Theme) {
        let palette: [(u8, u8, u8); 4] = match theme {
            Theme::Google => [
                (231, 71, 29),
                (255, 138, 61),
                (255, 224, 102),
                (118, 206, 68),
            ],
            Theme::Neon => [
                (255, 64, 129),
                (255, 215, 64),
                (64, 224, 255),
                (140, 255, 120),
            ],
        };
        for _ in 0..14 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let spd = cell * (1.8 + self.rng.f32() * 3.8);
            let col = palette[self.rng.usize(..palette.len())];
            let max_life = 0.28 + self.rng.f32() * 0.22;
            self.items.push(Particle {
                x: cx,
                y: cy,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                radius: cell * (0.09 + self.rng.f32() * 0.09),
                life: max_life,
                max_life,
                color: col,
            });
        }
    }

    pub fn spawn_victory_confetti(&mut self, bx: f32, by: f32, bw: f32, bh: f32, cell: f32) {
        let palette = [
            (255, 214, 68),
            (255, 92, 118),
            (66, 214, 255),
            (114, 238, 120),
            (196, 125, 255),
            (255, 160, 64),
        ];
        for _ in 0..140 {
            let x = bx + self.rng.f32() * bw;
            let y = by + self.rng.f32() * bh * 0.65;
            let ang = -std::f32::consts::FRAC_PI_2 + (self.rng.f32() - 0.5) * 2.2;
            let spd = cell * (2.5 + self.rng.f32() * 7.5);
            let max_life = 1.6 + self.rng.f32() * 1.1;
            self.items.push(Particle {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd,
                radius: cell * (0.11 + self.rng.f32() * 0.11),
                life: max_life,
                max_life,
                color: palette[self.rng.usize(..palette.len())],
            });
        }
    }

    pub fn update(&mut self, dt: f32, cell: f32) {
        let gravity = cell * 7.0;
        for p in &mut self.items {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += gravity * dt;
            p.vx *= 0.96;
            p.life -= dt;
        }
        self.items.retain(|p| p.life > 0.0);
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

fn fill_rect(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Color) {
    let Some(rect) = Rect::from_xywh(x, y, w, h) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

fn fill_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    if r <= 0.1 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.push_circle(cx, cy, r);
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}

fn stroke_segment(
    pixmap: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width: f32,
    color: Color,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

fn hsv_to_rgb(h_deg: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h_deg.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

fn snake_color(frac: f32, theme: Theme, time_s: f32) -> Color {
    match theme {
        Theme::Google => {
            // Vibrant Google-Snake royal cobalt head blending into rich electric cyan-blue tail!
            let r = (78.0 + (26.0 - 78.0) * frac).clamp(0.0, 255.0) as u8;
            let g = (124.0 + (178.0 - 124.0) * frac).clamp(0.0, 255.0) as u8;
            let b = (246.0 + (235.0 - 246.0) * frac).clamp(0.0, 255.0) as u8;
            Color::from_rgba8(r, g, b, 255)
        }
        Theme::Neon => {
            let hue = (190.0 + frac * 220.0 - time_s * 36.0).rem_euclid(360.0);
            let (r, g, b) = hsv_to_rgb(hue, 0.88, 0.98);
            Color::from_rgba8(r, g, b, 255)
        }
    }
}

fn cell_center(p: Pos, bx: f32, by: f32, cell: f32) -> (f32, f32) {
    (
        bx + (p.x as f32 + 0.5) * cell,
        by + (p.y as f32 + 0.5) * cell,
    )
}

/// Renders the entire Snake board (checkerboard, apple, smooth interpolated gradient tube,
/// apple-tracking eyes + flicking tongue, particles) inside `[bx, by, board_px, board_px]`.
#[allow(clippy::too_many_arguments)]
pub fn draw_board(
    pixmap: &mut Pixmap,
    bx: f32,
    by: f32,
    board_px: f32,
    game: &SnakeGame,
    alpha: f32,
    time_s: f32,
    particles: &ParticleSystem,
    theme: Theme,
) {
    let cell = board_px / game.width.max(game.height) as f32;
    let bw = cell * game.width as f32;
    let bh = cell * game.height as f32;
    let alpha = alpha.clamp(0.0, 1.0);

    // Outer garden/neon frame border
    let frame_pad = (cell * 0.24).max(6.0);
    let frame_col = match theme {
        Theme::Google => Color::from_rgba8(87, 138, 52, 255),
        Theme::Neon => Color::from_rgba8(44, 52, 74, 255),
    };
    fill_rect(
        pixmap,
        bx - frame_pad,
        by - frame_pad,
        bw + frame_pad * 2.0,
        bh + frame_pad * 2.0,
        frame_col,
    );

    // Crisp checkerboard tiles
    let (tile_a, tile_b) = match theme {
        Theme::Google => (
            Color::from_rgba8(170, 215, 81, 255),
            Color::from_rgba8(162, 209, 73, 255),
        ),
        Theme::Neon => (
            Color::from_rgba8(20, 24, 36, 255),
            Color::from_rgba8(25, 30, 44, 255),
        ),
    };
    for y in 0..game.height {
        for x in 0..game.width {
            let col = if (x + y).is_multiple_of(2) {
                tile_a
            } else {
                tile_b
            };
            fill_rect(
                pixmap,
                bx + x as f32 * cell,
                by + y as f32 * cell,
                cell + 0.5,
                cell + 0.5,
                col,
            );
        }
    }

    // Glossy 3D red apple with leaf, stem, shine, and gentle breathing pulse
    if let Some(food) = game.food {
        let (fx, fy) = cell_center(food, bx, by, cell);
        let pulse = 1.0 + (time_s * 5.2).sin() * 0.055;
        let r = cell * 0.37 * pulse;

        if theme == Theme::Neon {
            fill_circle(
                pixmap,
                fx,
                fy,
                r * 1.65,
                Color::from_rgba8(255, 64, 108, 42),
            );
            fill_circle(
                pixmap,
                fx,
                fy,
                r * 1.28,
                Color::from_rgba8(255, 64, 108, 76),
            );
        } else {
            // Soft grass drop shadow
            fill_circle(
                pixmap,
                fx + cell * 0.04,
                fy + cell * 0.09,
                r * 0.96,
                Color::from_rgba8(62, 96, 36, 70),
            );
        }
        // Main apple body (slightly warm scarlet)
        fill_circle(
            pixmap,
            fx,
            fy + cell * 0.03,
            r,
            Color::from_rgba8(231, 71, 29, 255),
        );
        // Deeper bottom-right shade
        fill_circle(
            pixmap,
            fx + r * 0.14,
            fy + cell * 0.03 + r * 0.14,
            r * 0.78,
            Color::from_rgba8(204, 48, 22, 110),
        );
        // Glossy specular shine
        fill_circle(
            pixmap,
            fx - r * 0.30,
            fy - r * 0.24,
            r * 0.24,
            Color::from_rgba8(255, 224, 210, 195),
        );
        // Stem
        stroke_segment(
            pixmap,
            fx,
            fy - r * 0.72,
            fx + r * 0.14,
            fy - r * 1.18,
            (cell * 0.08).max(2.0),
            Color::from_rgba8(116, 72, 34, 255),
        );
        // Leaf
        stroke_segment(
            pixmap,
            fx + r * 0.10,
            fy - r * 0.88,
            fx + r * 0.54,
            fy - r * 1.06,
            (cell * 0.16).max(3.5),
            Color::from_rgba8(82, 184, 52, 255),
        );
    }

    // Build silky-smooth interpolated polyline points from tail -> head
    let points = build_interpolated_spine(game, alpha, bx, by, cell);
    let body_width = cell * 0.76;

    // 1) Soft drop shadow / neon underglow along entire snake spine
    let (sh_dx, sh_dy, sh_w, sh_col) = match theme {
        Theme::Google => (
            cell * 0.05,
            cell * 0.09,
            body_width * 1.02,
            Color::from_rgba8(55, 92, 32, 62),
        ),
        Theme::Neon => (
            0.0,
            0.0,
            body_width * 1.38,
            Color::from_rgba8(90, 210, 255, 42),
        ),
    };
    if points.len() >= 2 {
        let mut pb = PathBuilder::new();
        pb.move_to(points[0].0 + sh_dx, points[0].1 + sh_dy);
        for &(px, py) in &points[1..] {
            pb.line_to(px + sh_dx, py + sh_dy);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(sh_col);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: sh_w,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    // 2) Colored rounded segments (tail -> head so head always draws cleanly on top!)
    let seg_count = points.len().saturating_sub(1).max(1) as f32;
    for (i, w) in points.windows(2).enumerate() {
        // frac = 1.0 at tail, 0.0 at head
        let frac = 1.0 - (i as f32 / seg_count);
        // Gentle tail taper on last 2 segments for organic look
        let taper = if i == 0 && points.len() > 3 {
            0.84
        } else if i == 1 && points.len() > 4 {
            0.93
        } else {
            1.0
        };
        let col = snake_color(frac, theme, time_s);
        stroke_segment(
            pixmap,
            w[0].0,
            w[0].1,
            w[1].0,
            w[1].1,
            body_width * taper,
            col,
        );
    }

    // 3) Subtle glossy center highlight along the snake's back
    if points.len() >= 2 {
        let mut pb = PathBuilder::new();
        pb.move_to(points[0].0, points[0].1 - cell * 0.06);
        for &(px, py) in &points[1..] {
            pb.line_to(px, py - cell * 0.06);
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(255, 255, 255, 36));
            paint.anti_alias = true;
            let stroke = Stroke {
                width: body_width * 0.28,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    // 4) Expressive Head (flicking tongue + apple-tracking Google Snake eyes!)
    if let Some(&(hx, hy)) = points.last() {
        let (dx, dy) = if points.len() >= 2 {
            let prev = points[points.len() - 2];
            let vx = hx - prev.0;
            let vy = hy - prev.1;
            let len = (vx * vx + vy * vy).sqrt();
            if len > 0.01 {
                (vx / len, vy / len)
            } else {
                (1.0, 0.0)
            }
        } else {
            (1.0, 0.0)
        };
        let px = -dy;
        let py = dx;

        // Cute red forked tongue flicking out when close to apple!
        if let Some(food) = game.food {
            let (fx, fy) = cell_center(food, bx, by, cell);
            let dist_cells = ((fx - hx).hypot(fy - hy)) / cell;
            if dist_cells < 2.6 && game.status == Status::Playing {
                let flick = (0.65 + 0.35 * (time_s * 18.0).sin()).clamp(0.3, 1.0);
                let base_x = hx + dx * (body_width * 0.45);
                let base_y = hy + dy * (body_width * 0.45);
                let tip_x = base_x + dx * (cell * 0.34 * flick);
                let tip_y = base_y + dy * (cell * 0.34 * flick);
                let tcol = Color::from_rgba8(235, 62, 74, 255);
                let tw = (cell * 0.075).max(2.0);
                stroke_segment(pixmap, base_x, base_y, tip_x, tip_y, tw, tcol);
                stroke_segment(
                    pixmap,
                    tip_x,
                    tip_y,
                    tip_x + (dx * 0.14 + px * 0.11) * cell,
                    tip_y + (dy * 0.14 + py * 0.11) * cell,
                    tw * 0.85,
                    tcol,
                );
                stroke_segment(
                    pixmap,
                    tip_x,
                    tip_y,
                    tip_x + (dx * 0.14 - px * 0.11) * cell,
                    tip_y + (dy * 0.14 - py * 0.11) * cell,
                    tw * 0.85,
                    tcol,
                );
            }
        }

        // Slightly fuller rounded head cap
        fill_circle(
            pixmap,
            hx,
            hy,
            body_width * 0.54,
            snake_color(0.0, theme, time_s),
        );

        // Two adorable cartoon eyes looking smoothly toward the apple!
        let (look_x, look_y) = if let Some(food) = game.food {
            let (fx, fy) = cell_center(food, bx, by, cell);
            let vx = fx - hx;
            let vy = fy - hy;
            let l = vx.hypot(vy).max(1.0);
            (vx / l, vy / l)
        } else {
            (dx, dy)
        };
        let eye_fwd = cell * 0.07;
        let eye_side = cell * 0.21;
        let eye_r = cell * 0.155;
        let pupil_r = eye_r * 0.54;
        let pupil_off = eye_r * 0.34;

        for side in [-1.0_f32, 1.0_f32] {
            let ex = hx + dx * eye_fwd + px * (eye_side * side);
            let ey = hy + dy * eye_fwd + py * (eye_side * side);
            fill_circle(pixmap, ex, ey, eye_r, Color::WHITE);
            if game.status == Status::Won {
                // Celebratory sparkly wide pupils!
                fill_circle(
                    pixmap,
                    ex,
                    ey,
                    pupil_r * 1.05,
                    Color::from_rgba8(24, 30, 52, 255),
                );
                fill_circle(
                    pixmap,
                    ex - pupil_r * 0.35,
                    ey - pupil_r * 0.35,
                    pupil_r * 0.38,
                    Color::WHITE,
                );
            } else {
                let cx = ex + look_x * pupil_off;
                let cy = ey + look_y * pupil_off;
                fill_circle(pixmap, cx, cy, pupil_r, Color::from_rgba8(22, 26, 44, 255));
                fill_circle(
                    pixmap,
                    cx - pupil_r * 0.32,
                    cy - pupil_r * 0.32,
                    pupil_r * 0.28,
                    Color::from_rgba8(255, 255, 255, 210),
                );
            }
        }
    }

    // 5) Juicy eat bursts & golden victory confetti
    for p in &particles.items {
        let a = ((p.life / p.max_life).clamp(0.0, 1.0) * 255.0) as u8;
        let r = p.radius * (0.45 + 0.55 * (p.life / p.max_life));
        fill_circle(
            pixmap,
            p.x,
            p.y,
            r,
            Color::from_rgba8(p.color.0, p.color.1, p.color.2, a),
        );
    }
}

/// Builds smooth interpolated spine coordinates from TAIL -> HEAD so the snake
/// glides like liquid across grid cells with zero teleporting!
fn build_interpolated_spine(
    game: &SnakeGame,
    alpha: f32,
    bx: f32,
    by: f32,
    cell: f32,
) -> Vec<(f32, f32)> {
    let body = &game.body;
    let prev = &game.prev_body;
    if body.is_empty() {
        return vec![];
    }
    let mut pts = Vec::with_capacity(body.len() + 2);

    // Smoothly retract tail from prev.back() -> body.back() (anchored when eating so growth glides!)
    let cur_tail = cell_center(*body.back().unwrap(), bx, by, cell);
    if !game.ate_last
        && let Some(&old_tail_pos) = prev.back()
    {
        let old_tail = cell_center(old_tail_pos, bx, by, cell);
        pts.push((
            old_tail.0 + (cur_tail.0 - old_tail.0) * alpha,
            old_tail.1 + (cur_tail.1 - old_tail.1) * alpha,
        ));
    }

    // Static interior anchor nodes from tail -> neck
    for &p in body.iter().rev() {
        pts.push(cell_center(p, bx, by, cell));
    }

    // Replace final head anchor with smoothly advancing head from prev.front() -> body.front()
    if let (Some(&old_head_pos), Some(last)) = (prev.front(), pts.last_mut()) {
        let old_head = cell_center(old_head_pos, bx, by, cell);
        let cur_head = cell_center(*body.front().unwrap(), bx, by, cell);
        *last = (
            old_head.0 + (cur_head.0 - old_head.0) * alpha,
            old_head.1 + (cur_head.1 - old_head.1) * alpha,
        );
    }
    pts
}

/// Draws a sleek rounded progress bar (used in both desktop & vertical video layouts).
pub fn draw_progress_bar(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    frac: f32,
    theme: Theme,
) {
    let r = h * 0.5;
    let (track_col, fill_col) = match theme {
        Theme::Google => (
            Color::from_rgba8(54, 88, 32, 255),
            Color::from_rgba8(138, 224, 72, 255),
        ),
        Theme::Neon => (
            Color::from_rgba8(32, 38, 56, 255),
            Color::from_rgba8(72, 224, 255, 255),
        ),
    };
    stroke_segment(pixmap, x + r, y + r, x + w - r, y + r, h, track_col);
    let fill_w = (w - h) * frac.clamp(0.0, 1.0);
    if fill_w > 0.5 {
        stroke_segment(pixmap, x + r, y + r, x + r + fill_w, y + r, h, fill_col);
    }
}
