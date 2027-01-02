//! The taskbar, executable and in-app header share one supersampled mark.
//! Units correspond to the central 72 units of the Android adaptive icon.
fn sample(x: f32, y: f32) -> Option<[u32; 3]> {
    let (u, v) = (x.abs(), y.abs());
    let norm = |a: f32, b: f32| a * a + b * b;
    if norm((u - 18.).max(0.), (v - 18.).max(0.)) > 18. * 18. {
        return None;
    }
    let white = [255; 3];
    let colour = if norm(x + 4., y + 4.) < 3.5 * 3.5 {
        white
    } else if norm(x, y) <= 13.5 * 13.5 {
        if norm(x + 1.7, y + 4.4) > 14.3 * 14.3 {
            [8, 127, 150]
        } else {
            [16, 62, 96]
        }
    } else {
        // Squared distance to a rounded corner plus its two short arms.
        let edge = if u.min(v) < 11. {
            norm((7. - u.min(v)).max(0.), u.max(v) - 22.)
        } else {
            (norm(u - 11., v - 11.).sqrt() - 11.).powi(2)
        };
        if edge > 3.7 * 3.7 {
            white
        } else {
            match (x < 0., y < 0.) {
                (true, true) => [4, 172, 140],
                (false, true) => [0, 155, 205],
                (false, false) => [53, 107, 233],
                (true, false) => [0, 125, 118],
            }
        }
    };
    Some(colour)
}

pub fn mark(n: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let mut rgb = [0; 3];
            let mut alpha = 0;
            let coordinate = |i: usize| (i as f32 + 0.5) * 18. / n as f32 - 36.;
            for sy in 0..4 {
                for sx in 0..4 {
                    if let Some(c) = sample(coordinate(4 * x + sx), coordinate(4 * y + sy)) {
                        for i in 0..3 {
                            rgb[i] += c[i];
                        }
                        alpha += 1;
                    }
                }
            }
            pixels.extend(rgb.map(|v| (v / alpha.max(1)) as u8));
            pixels.push((alpha * 255 / 16) as u8);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_has_a_white_tile_and_four_distinct_brackets() {
        assert_eq!(sample(35., 35.), None);
        assert_eq!(sample(0., 30.), Some([255; 3]));
        assert_eq!(sample(-4., -4.), Some([255; 3]));
        assert_eq!(sample(0., 0.), Some([16, 62, 96]));
        let mut corners = std::collections::HashSet::new();
        for x in [-11., 11.] {
            for y in [-22., 22.] {
                assert!(corners.insert(sample(x, y).unwrap()));
            }
        }
        for n in [16, 32, 64, 128, 256] {
            assert_eq!(mark(n).len(), n * n * 4);
        }
    }
}
