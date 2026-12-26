//! The same simple pixel geometry is used by the taskbar, title bar and app.
pub fn mark(n: usize) -> Vec<u8> {
    let mut p = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let (mut r, mut g, mut b, mut a) = (0, 0, 0, 0);
            for sy in 0..4 {
                for sx in 0..4 {
                    let u = ((4 * x + sx) as f32 + 0.5) / (n as f32 * 4.);
                    let v = ((4 * y + sy) as f32 + 0.5) / (n as f32 * 4.);
                    let dx = (u - 0.5).abs();
                    let dy = (v - 0.5).abs();
                    let d = |(x, y): (f32, f32)| x * x + y * y;
                    if d(((dx - 0.25).max(0.), (dy - 0.25).max(0.))) > 0.25 * 0.25 {
                        continue;
                    }
                    let ring = d(((dx - 0.164).max(0.), (dy - 0.164).max(0.)));
                    let on = ((0.07 * 0.07..0.147 * 0.147).contains(&ring) && dx.min(dy) > 0.078)
                        || d((dx, dy)) < 0.128 * 0.128;
                    let color = if on {
                        [8, 39, 39]
                    } else {
                        [
                            52 + (u * 43.) as u32,
                            230 - (v * 28.) as u32,
                            179 + (u * 15.) as u32,
                        ]
                    };
                    r += color[0];
                    g += color[1];
                    b += color[2];
                    a += 1;
                }
            }
            let q = a.max(1);
            p.extend_from_slice(&[
                (r / q) as u8,
                (g / q) as u8,
                (b / q) as u8,
                (a * 255 / 16) as u8,
            ]);
        }
    }
    p
}
