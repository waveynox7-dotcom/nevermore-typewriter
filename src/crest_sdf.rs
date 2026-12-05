/// Shared 2D signed-distance generator for Wednesday's boxed "WA" crest icon.
pub(crate) fn render_wa_crest_pixels(size: u32, bgra: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    let rows: Box<dyn Iterator<Item = u32>> = if bgra {
        Box::new((0..size).rev()) // ICO DIB stores bottom-up rows
    } else {
        Box::new(0..size)
    };
    for py in rows {
        for px in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..2 {
                for sx in 0..2 {
                    let u = (px as f32 + (sx as f32 + 0.5) * 0.5) / size as f32;
                    let v = (py as f32 + (sy as f32 + 0.5) * 0.5) / size as f32;
                    let c = sample_wa_crest(u, v);
                    for ch in 0..4 {
                        acc[ch] += c[ch];
                    }
                }
            }
            let r = (acc[0] * 0.25).round().clamp(0.0, 255.0) as u8;
            let g = (acc[1] * 0.25).round().clamp(0.0, 255.0) as u8;
            let b = (acc[2] * 0.25).round().clamp(0.0, 255.0) as u8;
            let a = (acc[3] * 0.25).round().clamp(0.0, 255.0) as u8;
            if bgra {
                out.extend_from_slice(&[b, g, r, a]);
            } else {
                out.extend_from_slice(&[r, g, b, a]);
            }
        }
    }
    out
}

fn sample_wa_crest(u: f32, v: f32) -> [f32; 4] {
    let pad = 0.04;
    let r = 0.14;
    let d_outer = sd_rounded_box(u - 0.5, v - 0.5, 0.5 - pad, 0.5 - pad, r);
    if d_outer > 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    if d_outer > -0.045 {
        return [36.0, 30.0, 25.0, 255.0];
    }
    let d_inner_box = sd_rounded_box(u - 0.5, v - 0.5, 0.34, 0.28, 0.015).abs();
    let d_w = sd_polyline(
        u,
        v,
        &[
            (0.22, 0.31),
            (0.29, 0.69),
            (0.36, 0.48),
            (0.43, 0.69),
            (0.50, 0.31),
        ],
    );
    let d_a = sd_polyline(u, v, &[(0.55, 0.69), (0.67, 0.31), (0.79, 0.69)]);
    if d_w < 0.040 || d_a < 0.040 {
        return [42.0, 32.0, 22.0, 255.0];
    }
    if d_inner_box < 0.018 {
        return [82.0, 64.0, 46.0, 255.0];
    }
    [210.0, 204.0, 192.0, 255.0]
}

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

fn sd_polyline(px: f32, py: f32, pts: &[(f32, f32)]) -> f32 {
    let mut best = f32::MAX;
    for win in pts.windows(2) {
        let (ax, ay) = win[0];
        let (bx, by) = win[1];
        let vx = bx - ax;
        let vy = by - ay;
        let wx = px - ax;
        let wy = py - ay;
        let len_sq = vx * vx + vy * vy;
        let t = if len_sq > 0.0 {
            ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dx = px - (ax + t * vx);
        let dy = py - (ay + t * vy);
        best = best.min((dx * dx + dy * dy).sqrt());
    }
    best
}
