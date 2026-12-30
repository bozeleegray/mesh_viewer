//! Heads of the chromatic and metallic dragons, from `detailed/dragon_heads.py`: the skull of `kits::dragon` with the horns,
//! frills and crests of each color.
use crate::geom::{rot, v, M3, V3};
use crate::kits::bones::bezier_tube;
use crate::kits::dragon::{self, Skull};
use crate::kits::limbs::FlatCone;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Black,
    Blue,
    Brass,
    Bronze,
    Copper,
    Gold,
    Green,
    Red,
    /// No Python original: the shadow dragons (#1077).
    Shadow,
    Silver,
    White,
}

/// Horn along the curve b, with growth rings: shallow grooves at the given places from 0 to 1.
fn horn(cfg: &Cfg, det: &mut Vec<Op>, b: [V3; 3], r0: f64, rings: &[f64]) {
    let tip = cfg.tip(0.14);
    let at = |t: f64| b[0] * (1.0 - t).powi(2) + b[1] * (2.0 * (1.0 - t) * t) + b[2] * (t * t);
    det.extend(bezier_tube(b[0], b[1], b[2], r0, tip, 14, 0.3));
    for &t in rings {
        let q = at(t);
        det.push(sub(Ring(q, (at(t + 0.01) - q).unit(), r0 + (tip - r0) * t + 0.02, 0.09), 0.04));
    }
}

/// The head of a dragon of this color. c: cranium center; r0: local-to-world rotation (local -Y forward, +Z up).
pub fn head(cfg: &Cfg, color: Color, c: V3, r0: M3, jaw_open: f64) -> Skull {
    if color == Color::Green {
        return dragon::head(cfg, c, r0, jaw_open);
    }
    let mut s = dragon::skull(cfg, c, r0, jaw_open, V3::splat(1.0));
    let (rj, mut det) = (rot(jaw_open, 0.0, 0.0), std::mem::take(&mut s.det));
    let p = |q: V3| c + r0 * q;
    let hinge = v(0.0, 1.0, -1.15);
    let jaw = |q: V3| p(hinge + rj * (q - hinge));
    let rf = |r: f64| cfg.r_feature(r);
    let t_fin = cfg.pick(0.7, 1.1);
    let fin = |a: V3, b: V3, w: f64, side: V3| add(FlatCone::new(a, b, w, rf(0.22), t_fin, side).rounded(0.3 * t_fin), 0.2);
    let ray = |a: V3, b: V3, r: f64| add(Cone(a, b, rf(r), cfg.tip(0.12)), 0.08);
    const RINGS: [f64; 4] = [0.18, 0.32, 0.46, 0.6];
    match color {
        Color::Green => unreachable!("handled above"),
        Color::Red => {
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.2, 1.2, 1.5)), p(v(sx * 1.9, 4.0, 3.2)), p(v(sx * 2.0, 7.2, 3.0))], 0.9, &RINGS);
                // small horns along the brow and cheek
                for j in (0..4).map(f64::from) {
                    let a = p(v(sx * (1.45 + 0.12 * j), -1.6 + 1.0 * j, 1.0 - 0.55 * j));
                    det.push(add(Cone(a, a + r0 * v(sx * 0.5, 0.9, 0.4), rf(0.4), cfg.tip(0.1)), 0.12));
                }
            }
            // crest of head spikes
            for j in (0..5).map(f64::from) {
                let a = p(v(0.0, 0.6 + 0.9 * j, 1.8 - 0.2 * j));
                det.push(add(Cone(a, a + r0 * v(0.0, 0.6, 1.0 - 0.12 * j), rf(0.45), cfg.tip(0.12)), 0.12));
            }
        }
        Color::Blue => {
            // great snout horn
            let a = p(v(0.0, -4.6, 0.9));
            det.extend(bezier_tube(a, a + r0 * v(0.0, -0.2, 1.8), a + r0 * v(0.0, 0.8, 3.6), 0.85, cfg.tip(0.14), 12, 0.3));
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.1, 1.0, 1.4)), p(v(sx * 1.4, 2.6, 2.2)), p(v(sx * 1.5, 3.8, 2.0))], 0.6, &[0.3, 0.55]);
                // frilled ears
                for (j, (dy, dz)) in [(2.4, 0.6), (2.6, 1.4), (2.0, 2.0)].into_iter().enumerate() {
                    let a = p(v(sx * 1.9, 0.9, 0.4 + 0.2 * j as f64));
                    let b = a + r0 * v(sx * 1.2, dy, dz);
                    det.push(fin(a, b, 0.7, r0 * v(0.0, -dz, dy)));
                    det.push(ray(a, b, 0.3));
                }
            }
        }
        Color::Black => {
            for sx in [-1.0, 1.0] {
                // curving forward
                horn(cfg, &mut det, [p(v(sx * 1.2, 1.1, 1.3)), p(v(sx * 2.2, 2.4, 2.8)), p(v(sx * 2.0, -1.6, 3.0))], 0.85, &RINGS);
                det.push(sub(Sphere(p(v(sx * 0.7, -1.5, 0.6)), 0.6), 0.15)); // deep, skull-like sockets
                det.push(add(Ellipsoid(p(v(sx * 1.0, -2.6, 0.4)), v(0.45, 1.6, 0.4), r0), 0.2)); // gaunt cheek ridge
            }
        }
        Color::White => {
            // crest frill webbed between spines
            for j in (0..6).map(f64::from) {
                let a = p(v(0.0, 0.4 + 0.9 * j, 1.8 - 0.25 * j));
                let b = a + r0 * v(0.0, 1.4, 1.6 - 0.2 * j);
                det.push(fin(a, b, 0.9, r0 * v(1.0, 0.0, 0.0)));
                det.push(ray(a, b, 0.32));
            }
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.2, 1.2, 1.2)), p(v(sx * 2.0, 3.0, 1.0)), p(v(sx * 2.4, 4.6, 0.4))], 0.6, &[0.35]);
            }
            s.body.push(add(Ellipsoid(p(v(0.0, -6.1, 0.3)), v(0.9, 0.9, 0.7), r0), 0.4)); // beaked snout
        }
        Color::Brass => {
            // blade-like head plate: stacked swept fins flaring back from the brow
            for j in (0..5).map(f64::from) {
                let a = p(v(0.0, -0.8 + 0.7 * j, 1.6 + 0.1 * j));
                let b = a + r0 * v(0.0, 2.6 + 0.3 * j, 1.4 - 0.15 * j);
                for sx in [-1.0, 1.0] {
                    let (a, b) = (a + r0 * v(sx * 0.5, 0.0, 0.0), b + r0 * v(sx * (0.9 + 0.35 * j), 0.0, 0.0));
                    det.push(fin(a, b, 1.0, r0 * v(0.0, -1.0, 2.0)));
                }
            }
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.3, 1.0, 1.0)), p(v(sx * 2.2, 3.0, 1.0)), p(v(sx * 2.6, 4.6, 0.4))], 0.6, &[0.35]);
            }
            // chin ridge
            for j in (0..3).map(f64::from) {
                let a = jaw(v(0.0, -4.4 + 1.3 * j, -2.1));
                det.push(fin(a, a + r0 * rj * v(0.0, 0.9, -0.9), 0.6, r0 * v(1.0, 0.0, 0.0)));
            }
        }
        Color::Bronze => {
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.15, 1.2, 1.4)), p(v(sx * 1.6, 3.8, 2.0)), p(v(sx * 1.4, 6.4, 1.2))], 0.75, &RINGS);
                // ridged frill fanned between horn and jaw
                for j in (0..4).map(f64::from) {
                    let a = p(v(sx * 1.8, 1.0 + 0.2 * j, 0.9 - 0.55 * j));
                    let b = a + r0 * v(sx * 0.9, 2.6, 0.3 - 0.3 * j);
                    det.push(fin(a, b, 0.8, r0 * v(0.0, -(0.3 - 0.3 * j), 2.6)));
                    det.push(ray(a, b, 0.3));
                }
                // jaw tendrils
                let a = jaw(v(sx * 1.2, -2.8, -2.0));
                det.extend(bezier_tube(a, a + r0 * v(sx * 0.3, 0.4, -1.0), a + r0 * v(sx * 0.4, 1.3, -1.8), rf(0.38), rf(0.24), 6, 0.1));
            }
        }
        Color::Copper => {
            for sx in [-1.0, 1.0] {
                let b = [p(v(sx * 1.0, 1.0, 1.5)), p(v(sx * 1.3, 4.4, 2.1)), p(v(sx * 1.4, 7.8, 1.8))]; // straight back
                horn(cfg, &mut det, b, 0.8, &[0.14, 0.26, 0.38, 0.5, 0.62, 0.74]);
                // heavy brow
                let brow = Ellipsoid(p(v(sx * 1.2, -1.4, 1.25)), v(0.95, 2.0, 0.65), r0 * rot(0.0, sx * 10.0, sx * 8.0));
                s.body.push(add(brow, 0.45));
            }
        }
        Color::Gold => {
            for sx in [-1.0, 1.0] {
                horn(cfg, &mut det, [p(v(sx * 1.15, 1.2, 1.5)), p(v(sx * 1.8, 3.6, 2.6)), p(v(sx * 1.9, 5.8, 2.2))], 0.75, &[0.3, 0.55]);
                // whiskers
                for (a, d1, d2) in [
                    (p(v(sx * 0.9, -5.6, -0.2)), v(sx * 0.8, 0.6, -1.0), v(sx * 1.3, 2.0, -2.2)),
                    (jaw(v(sx * 1.0, -4.0, -2.0)), v(sx * 0.4, 0.8, -1.2), v(sx * 0.6, 2.2, -2.0)),
                ] {
                    det.extend(bezier_tube(a, a + r0 * d1, a + r0 * d2, rf(0.38), rf(0.24), 7, 0.1));
                }
                // soft frills behind the jaw
                for j in (0..2).map(f64::from) {
                    let a = p(v(sx * 1.85, 1.4, -0.7 + 0.5 * j));
                    det.push(fin(a, a + r0 * v(sx * 0.8, 2.4, -0.4 + 0.6 * j), 0.8, r0 * v(0.0, 0.4 - 0.6 * j, 2.4)));
                }
            }
        }
        Color::Shadow => {
            for sx in [-1.0, 1.0] {
                // two pairs of smooth horns, swept back like smoke in a draft
                det.extend(bezier_tube(p(v(sx * 1.1, 1.2, 1.4)), p(v(sx * 1.5, 4.6, 1.6)), p(v(sx * 2.4, 7.4, 4.4)), 0.8, cfg.tip(0.14), 14, 0.3));
                det.extend(bezier_tube(p(v(sx * 1.7, 1.0, 0.3)), p(v(sx * 2.8, 3.4, -0.2)), p(v(sx * 3.2, 5.4, 1.4)), 0.6, cfg.tip(0.14), 12, 0.25));
                det.push(sub(Sphere(p(v(sx * 0.75, -1.5, 0.6)), 0.55), 0.15)); // hollow sockets
                // tatters behind the jaw
                for j in (0..3).map(f64::from) {
                    let a = p(v(sx * 1.7, 0.4 + 0.5 * j, -0.7 - 0.45 * j));
                    det.extend(bezier_tube(a, a + r0 * v(sx * 0.8, 1.3, -0.3), a + r0 * v(sx * 0.7, 3.0 - 0.4 * j, 0.4 - 0.3 * j), rf(0.45), rf(0.22), 7, 0.12));
                }
            }
            // crest of wisps
            for j in (0..5).map(f64::from) {
                let a = p(v(0.0, -0.2 + 0.9 * j, 1.8 - 0.22 * j));
                det.extend(bezier_tube(a, a + r0 * v(0.0, 0.5, 1.3), a + r0 * v(0.0, 2.2, 1.9 - 0.2 * j), rf(0.5), rf(0.22), 7, 0.12));
            }
        }
        Color::Silver => {
            // sweeping head frill webbed back from the brow
            for j in (0..5).map(f64::from) {
                for sx in [-1.0, 1.0] {
                    let a = p(v(sx * (0.6 + 0.25 * j), 0.9 * j, 1.7 - 0.15 * j));
                    let b = a + r0 * v(sx * 0.6, 2.2, 0.9 - 0.15 * j);
                    det.push(fin(a, b, 0.9, r0 * v(sx * 1.0, 0.0, 0.3)));
                    det.push(ray(a, b, 0.3));
                }
            }
            // chin frill
            for j in (0..3).map(f64::from) {
                let a = jaw(v(0.0, -4.6 + 1.3 * j, -2.1));
                det.push(fin(a, a + r0 * rj * v(0.0, 0.9, -1.0), 0.6, r0 * v(1.0, 0.0, 0.0)));
            }
        }
    }
    s.det = det;
    s
}
