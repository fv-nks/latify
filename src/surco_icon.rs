//! Latify's mark: a lime disc with one line that takes a leap, as a heartbeat
//! does. The window, the tray, the pages and the Windows icon all draw it here.

/// Where the line turns, on a disc of radius 96 with y down, before it leans.
const TURNS: [[f32; 2]; 7] = [
    [-64.0, 0.0],
    [-47.0, 0.0],
    [-27.0, -31.0],
    [1.0, 37.0],
    [27.0, -31.0],
    [47.0, 0.0],
    [64.0, 0.0],
];
/// How far it leans, as its sine and cosine: 22 degrees up to the right.
const LEAN: [f32; 2] = [-0.374_606_6, 0.927_183_87];
/// The disc's share of the picture's side.
pub const DISC: f32 = 0.94;
const STEPS: usize = 14;

/// The line as short straight pieces: round at each turn, steep between them.
fn line() -> Vec<[f32; 2]> {
    let mut points = Vec::with_capacity(TURNS.len() * STEPS);
    for pair in TURNS.windows(2) {
        let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
        let hold = (x1 - x0) * if y0 == y1 { 0.3 } else { 0.46 };
        for step in 0..=STEPS {
            let t = step as f32 / STEPS as f32;
            let m = 1.0 - t;
            let [a, b, c, d] = [m * m * m, 3.0 * m * m * t, 3.0 * m * t * t, t * t * t];
            let x = a * x0 + b * (x0 + hold) + c * (x1 - hold) + d * x1;
            let y = (a + b) * y0 + (c + d) * y1;
            points.push([x * LEAN[1] - y * LEAN[0] + 1.0, x * LEAN[0] + y * LEAN[1]]);
        }
    }
    points
}

fn distance(line: &[[f32; 2]], x: f32, y: f32) -> f32 {
    line.windows(2)
        .map(|ends| {
            let [[ax, ay], [bx, by]] = [ends[0], ends[1]];
            let (dx, dy) = (bx - ax, by - ay);
            let long = (dx * dx + dy * dy).max(1e-6);
            let t = (((x - ax) * dx + (y - ay) * dy) / long).clamp(0.0, 1.0);
            (x - ax - t * dx).powi(2) + (y - ay - t * dy).powi(2)
        })
        .fold(f32::MAX, f32::min)
        .sqrt()
}

/// The mark on a square of `n` pixels, as straight RGBA.
pub fn icon(n: usize) -> Vec<u8> {
    let line = line();
    // Units of the mark in a pixel.
    let unit = 192.0 / (n as f32 * DISC);
    // Thicker where there are few pixels to tell it by.
    let half = 7.4 + (60.0 / n as f32).min(3.6);
    let mut rgba = Vec::with_capacity(n * n * 4);
    for row in 0..n {
        for column in 0..n {
            let [x, y] = [column, row].map(|at| (at as f32 + 0.5 - n as f32 / 2.0) * unit);
            let disc = ((96.0 - x.hypot(y)) / unit + 0.5).clamp(0.0, 1.0);
            if disc <= 0.0 {
                rgba.extend([0; 4]);
                continue;
            }
            let along = (0.5 + (x + y) / 200.0 * 0.95).clamp(0.0, 1.0);
            let ink = ((half - distance(&line, x, y)) / unit + 0.5).clamp(0.0, 1.0);
            let tones = [
                [200.0, 37.0, 6.0f32],
                [255.0, 181.0, 20.0],
                [77.0, 98.0, 15.0],
            ];
            for [from, to, dark] in tones {
                let face = from + (to - from) * along;
                rgba.push((face + (dark - face) * ink).round() as u8);
            }
            rgba.push((disc * 255.0).round() as u8);
        }
    }
    rgba
}
