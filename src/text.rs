use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};
use std::path::Path;
use tiny_skia::Pixmap;

pub struct TextRenderer {
    font: FontArc,
}

impl TextRenderer {
    pub fn load() -> Self {
        let candidates = [
            "C:/Windows/Fonts/segoeuib.ttf",
            "C:/Windows/Fonts/arialbd.ttf",
            "assets/fonts/BebasNeue-Regular.ttf",
        ];
        for path in candidates {
            if Path::new(path).exists()
                && let Ok(bytes) = std::fs::read(path)
                && let Ok(font) = FontArc::try_from_vec(bytes)
            {
                return Self { font };
            }
        }
        panic!("Could not load any bold TrueType font");
    }

    pub fn measure_width(&self, text: &str, px: f32) -> f32 {
        let scaled = self.font.as_scaled(PxScale::from(px));
        let mut x = 0.0_f32;
        let mut prev = None;
        for ch in text.chars() {
            let gid = self.font.glyph_id(ch);
            if let Some(p) = prev {
                x += scaled.kern(p, gid);
            }
            x += scaled.h_advance(gid);
            prev = Some(gid);
        }
        x
    }

    /// Draws horizontally centered text with a crisp dark drop-shadow/outline for high mobile legibility.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_centered(
        &self,
        pixmap: &mut Pixmap,
        cx: f32,
        baseline_y: f32,
        px: f32,
        text: &str,
        color: (u8, u8, u8),
        outline: Option<(u8, u8, u8, f32)>,
    ) {
        let w = self.measure_width(text, px);
        let start_x = cx - w * 0.5;
        if let Some((or, og, ob, rad)) = outline {
            let r = rad.round() as i32;
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    if (dx * dx + dy * dy) as f32 <= (rad + 0.5) * (rad + 0.5) {
                        self.draw_left(
                            pixmap,
                            start_x + dx as f32,
                            baseline_y + dy as f32,
                            px,
                            text,
                            (or, og, ob),
                            0.85,
                        );
                    }
                }
            }
        }
        self.draw_left(pixmap, start_x, baseline_y, px, text, color, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_left(
        &self,
        pixmap: &mut Pixmap,
        start_x: f32,
        baseline_y: f32,
        px: f32,
        text: &str,
        color: (u8, u8, u8),
        alpha_scale: f32,
    ) {
        let scale = PxScale::from(px);
        let scaled = self.font.as_scaled(scale);
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let data = pixmap.data_mut();

        let mut caret_x = start_x;
        let mut prev = None;
        for ch in text.chars() {
            let gid = self.font.glyph_id(ch);
            if let Some(p) = prev {
                caret_x += scaled.kern(p, gid);
            }
            let glyph = gid.with_scale_and_position(scale, point(caret_x, baseline_y));
            if let Some(outlined) = self.font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, cov| {
                    let cov = (cov * alpha_scale).clamp(0.0, 1.0);
                    if cov <= 0.004 {
                        return;
                    }
                    let px_x = bounds.min.x as i32 + gx as i32;
                    let px_y = bounds.min.y as i32 + gy as i32;
                    if px_x < 0 || px_y < 0 || px_x >= pw || px_y >= ph {
                        return;
                    }
                    let idx = ((px_y * pw + px_x) * 4) as usize;
                    // Pixmap stores premultiplied RGBA; blend over opaque background cleanly.
                    let inv = 1.0 - cov;
                    let dr = data[idx] as f32;
                    let dg = data[idx + 1] as f32;
                    let db = data[idx + 2] as f32;
                    data[idx] = (color.0 as f32 * cov + dr * inv).round().clamp(0.0, 255.0) as u8;
                    data[idx + 1] =
                        (color.1 as f32 * cov + dg * inv).round().clamp(0.0, 255.0) as u8;
                    data[idx + 2] =
                        (color.2 as f32 * cov + db * inv).round().clamp(0.0, 255.0) as u8;
                    data[idx + 3] = 255;
                });
            }
            caret_x += scaled.h_advance(gid);
            prev = Some(gid);
        }
    }
}
