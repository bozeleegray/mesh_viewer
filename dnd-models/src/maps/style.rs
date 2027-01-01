//! Ink lines and soft light of the battle maps, as in `dnd-maps/src/maplib/style.py`. Only what needs no operations on areas is here:
//! shadows, washes, crowns and rock faces wait for the 2D geometry (#2380). Points are on the grid, in squares.
use super::grid::{Point, Sheet, COLS, PITCH, ROWS};
use super::palette::{Color, SUN};
use super::pdf::{Canvas, Paint};
use super::random::Random;

pub const SHADOW: Color = [0.10, 0.12, 0.10];
pub const WARM: Color = [1.0, 0.93, 0.62];

/// Opacity of one of `steps` layers that together have the opacity `alpha`.
fn layer(alpha: f64, steps: u32) -> f64 {
    1.0 - (1.0 - alpha).powf(1.0 / f64::from(steps))
}

/// Line through the points, `width` in points of the page.
pub fn ink_line(cv: &mut Canvas, sheet: &Sheet, points: &[Point], width: f64, color: Color, alpha: f64) {
    if points.len() < 2 {
        return;
    }
    cv.scope(|cv| {
        cv.stroke_color(color);
        cv.line_width(width);
        cv.round_caps(true);
        cv.round_joins(true);
        if alpha < 1.0 {
            cv.stroke_alpha(alpha);
        }
        sheet.path(cv, points, false);
        cv.draw(Paint::Stroke);
    });
}

/// Soft pool of light or color about a point, `radius` squares wide; `squash`: its height against its width.
pub fn glow(cv: &mut Canvas, sheet: &Sheet, center: Point, radius: f64, color: Color, alpha: f64, steps: u32, squash: f64) {
    let [x, y] = sheet.p(center);
    cv.scope(|cv| {
        cv.fill_color(color);
        cv.fill_alpha(layer(alpha, steps));
        for i in 1..=steps {
            let r = radius * PITCH * f64::from(i) / f64::from(steps);
            cv.ellipse(x, y, r, r * squash);
            cv.draw(Paint::Fill);
        }
    });
}

/// `n` slanting bands of sunlight over the whole map, at `angle` degrees.
pub fn light_shafts(cv: &mut Canvas, sheet: &Sheet, rng: &mut Random, n: u32, alpha: f64, angle: f64) {
    const LONG: f64 = 60.0;
    const STEPS: u32 = 5;
    let (sin, cos) = angle.to_radians().sin_cos();
    let u = [cos, -sin];
    for _ in 0..n {
        let c = [rng.uniform(4.0, f64::from(COLS) - 4.0), rng.uniform(3.0, f64::from(ROWS) - 3.0)];
        let w = rng.uniform(1.5, 3.5);
        cv.scope(|cv| {
            cv.fill_color(SUN);
            cv.fill_alpha(layer(alpha, STEPS));
            for i in 1..=STEPS {
                let w = w * f64::from(i) / f64::from(STEPS);
                let corner = |a: f64, b: f64| [c[0] + u[0] * LONG * a - u[1] * w * b, c[1] + u[1] * LONG * a + u[0] * w * b];
                sheet.path(cv, &[corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0), corner(-1.0, -1.0)], true);
                cv.draw(Paint::Fill);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::grid::Paper;

    #[test]
    fn layers_add_up() {
        let a = layer(0.3, 7);
        assert!((1.0 - (1.0 - a).powi(7) - 0.3).abs() < 1e-12);
    }

    /// A line of two points, seven pools, two bands of five layers; one point gives no line.
    #[test]
    fn drawn_shapes() {
        let (sheet, mut cv) = (Sheet::new(Paper::ArchE), Canvas::new());
        ink_line(&mut cv, &sheet, &[[0.0, 0.0]], 1.0, SHADOW, 1.0);
        ink_line(&mut cv, &sheet, &[[0.0, 0.0], [46.0, 34.0]], 1.0, SHADOW, 0.5);
        glow(&mut cv, &sheet, [23.0, 17.0], 2.0, WARM, 0.3, 7, 0.5);
        light_shafts(&mut cv, &sheet, &mut Random::new(1), 2, 0.16, -35.0);
        let c = cv.commands();
        let count = |name: &str| c.iter().filter(|c| c.0 == name).count();
        assert_eq!((count("S"), count("f"), count("h"), count("q"), count("Q")), (1, 17, 17, 4, 4));
        let lines: Vec<_> = c.iter().filter(|c| c.0 == "m" || c.0 == "l").map(|c| c.1.clone()).collect();
        assert_eq!(lines[..2], [vec![72.0, 2520.0], vec![3384.0, 72.0]]);
        // the widest pool reaches two squares to the right of the middle
        assert_eq!(lines[8], [1728.0 + 144.0, 1296.0]);
    }
}
