//! Sarimanok (#173), Medium, 25 mm base: the legendary bird of the Maranao people of Mindanao, a sign of good fortune, with
//! colorful wings, a feathered tail and scrolls all over its head. It has settled on the top of a sultan's umbrella, where it
//! belongs, with a fish in its beak, and the fish looks more surprised than fortunate.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::folklore::{fish, scroll};
use crate::kits::place;
use crate::kits::temple_folk::feather;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// The umbrella: radius and height of its silk, over the base top.
const SILK: f64 = 10.4;
const TALL: f64 = 5.6;

/// Height of the silk at the distance r from the middle, 0 to 1 of its radius, at the angle a.
fn silk(q: f64, a: f64) -> f64 {
    // it sinks between the eight ribs, more toward the rim
    0.6 + (TALL - 0.6) * (1.0 - q * q).max(0.0).sqrt() - 0.75 * q * (0.5 - 0.5 * (8.0 * a).cos())
}

fn on_silk(q: f64, a: f64, lift: f64) -> V3 {
    at(SILK * q * a.sin(), -SILK * q * a.cos(), silk(q, a) + lift)
}

fn head_frame() -> Local {
    Local(at(0.0, -3.7, 19.6), rot(4.0, 0.0, 0.0), 1.0)
}

fn umbrella(cfg: &Cfg) -> Vec<Op> {
    let top = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let h = silk((r / SILK).min(1.0), p[0].atan2(-p[1]));
        (0.55 * (p[2] - H - h)).max(r - SILK)
    };
    let mut o = vec![add(Func(top, v(-SILK, -SILK, H - 0.7), v(SILK, SILK, H + TALL + 0.2)), 0.0)];
    for a in round(8, 0.0) {
        let rib: Vec<V3> = linspace(0.12, 0.985, 9).map(|q| on_silk(q, a, 0.05)).collect();
        o.push(add(curve(&rib, &[cfg.pick(0.34, 0.46)]), 0.08));
        // scroll on every panel
        let (b, q) = (a + TAU / 16.0, 0.72);
        let p = on_silk(q, b, 0.12);
        let n = (on_silk(q, b + 0.05, 0.0) - on_silk(q, b - 0.05, 0.0)).cross(on_silk(q + 0.03, b, 0.0) - on_silk(q - 0.03, b, 0.0)).unit();
        let n = if n[2] < 0.0 { -n } else { n };
        let x = v(b.cos(), b.sin(), 0.0).perp(n);
        for s in [-1.0, 1.0] {
            o.push(scroll(cfg, p + x * (0.95 * s), M3([x * -s, n.cross(x * -s), n]), 0.85, 1.35, s, cfg.pick(0.25, 0.4)));
        }
    }
    // fringe of tassels at the rim
    let n = cfg.choose(40, 24);
    for a in round(n, 0.04) {
        let p = |z: f64| at((SILK - 0.05) * a.sin(), -(SILK - 0.05) * a.cos(), z);
        o.push(add(Cone(p(0.75), p(-0.2), cfg.pick(0.4, 0.5), cfg.pick(0.5, 0.6)), 0.05));
    }
    // the knob it stands on
    o.push(add(place::Disc { a: at(0.0, 0.0, TALL - 0.6), b: at(0.0, 0.0, TALL + 0.7), ra: 3.1, rb: 2.7, ease: 0.3 }, 0.15));
    o.push(add(hoop(at(0.0, 0.0, TALL + 0.35), UP, 2.85, cfg.pick(0.36, 0.48)), 0.06));
    o
}

/// Breast high, neck in a curve; the feet close on the edge of the knob.
fn bird(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(union![1.2; Ellipsoid(at(0.0, 0.9, 12.3), v(2.7, 3.9, 2.8), rot(-24.0, 0.0, 0.0)), Cone(at(0.0, 3.0, 13.0), at(0.0, 5.4, 14.6), 1.9, 1.2)], 0.1),
        add(curve(&[at(0.0, -1.2, 13.2), at(0.0, -3.0, 15.4), at(0.0, -3.6, 17.6), at(0.0, -3.7, 19.4)], &[2.0, 1.55, 1.2, 1.15]), 0.7),
    ];
    // breast feathers in rows
    for (row, (z, y, r)) in [(10.7, -1.9, 1.5), (11.9, -2.5, 1.8), (13.1, -2.75, 1.8), (14.3, -2.95, 1.6), (15.4, -3.75, 1.3), (16.5, -4.2, 1.1)].into_iter().enumerate() {
        let n = if row % 2 == 0 { 5 } else { 4 };
        for a in linspace(-58.0, 58.0, n) {
            let (s, c) = a.to_radians().sin_cos();
            let p = at(r * 1.35 * s, y + r * 0.75 * (1.0 - c), z);
            let w = cfg.pick(0.62, 0.72);
            o.push(add(Ellipsoid(p, v(w, cfg.pick(0.32, 0.45), 0.95), rot(-18.0, 0.0, a)), 0.05));
        }
    }
    for s in [-1.0, 1.0] {
        let (hip, hock, foot) = (at(1.3 * s, 0.9, 11.0), at(1.55 * s, 1.5, 8.5), at(1.5 * s, -0.2, TALL + 1.1));
        o.push(add(Cone(hip, hock, 1.35, 0.72), 0.5));
        o.push(add(Cone(hock, foot, 0.62, 0.56), 0.15));
        for (a, len) in [(-34.0, 1.7), (0.0, 2.0), (34.0, 1.7), (180.0, 1.35)] {
            let (sn, c) = f64::to_radians(a + 8.0 * s).sin_cos();
            let q = |d: f64, z: f64| foot + v(d * sn, -d * c, z);
            let r = cfg.pick(0.38, 0.5);
            o.push(add(curve(&[foot, q(0.6 * len, 0.0), q(len, -0.35), q(len + 0.45, -1.15)], &[0.5, r + 0.04, r, cfg.pick(0.24, 0.48)]), 0.08));
        }
        // spur
        o.push(add(Cone(mix(hock, foot, 0.55), mix(hock, foot, 0.55) + v(-0.2 * s, 1.0, 0.45), 0.4, cfg.pick(0.24, 0.46)), 0.08));
    }
    o
}

/// Wings half spread, each with a scroll on the shoulder, and the tail: plumes that end in scrolls.
fn plumes(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (root, wrist) = (at(2.0 * s, -0.4, 13.6), at(5.2 * s, -1.0, 16.8));
        let face = v(0.35 * s, -1.0, 0.2).unit();
        o.push(add(union![0.6; Cone(root, wrist, 1.25, 0.85), Ellipsoid(mix(root, wrist, 0.5) + v(0.35 * s, 0.35, -0.7), v(1.9, 0.7, 1.7), rot(0.0, 0.0, 12.0 * s))], 0.5));
        let n = cfg.choose(7, 5);
        for (i, t) in linspace(0.0, 1.0, n).enumerate() {
            // from the outermost, pointing up, to the innermost, pointing back
            let a = (62.0 - 92.0 * t).to_radians();
            let dir = v(s * (0.42 + 0.5 * t), 0.18 + 0.5 * t, a.sin());
            let from = mix(wrist, root, 0.85 * t) + v(0.0, 0.12 * i as f64, 0.0);
            o.extend(feather(cfg, from, dir, face, 6.6 - 1.7 * t, cfg.pick(0.92, 1.1), v(0.35 * s, 0.4, -0.2)));
        }
        // coverts
        for t in linspace(0.05, 0.9, cfg.choose(5, 3)) {
            let p = mix(wrist, root, t) + face * 0.62;
            o.push(add(Ellipsoid(p + v(0.35 * s, 0.0, -0.75), v(0.75, cfg.pick(0.34, 0.46), 1.2), rot(0.0, -28.0 * s, 12.0 * s)), 0.05));
        }
        let c = mix(root, wrist, 0.55) + face * 1.02;
        let x = v(s, 0.35, 0.0).perp(face);
        o.push(scroll(cfg, c, M3([x, face.cross(x), face]), 1.05, 1.6, s, cfg.pick(0.27, 0.42)));
    }
    // tail
    let from = at(0.0, 5.0, 14.4);
    let n = cfg.choose(7, 5);
    for (i, k) in linspace(-1.0, 1.0, n).enumerate() {
        let up = 1.0 - 0.45 * k * k;
        let end = at(5.2 * k, 9.0 - 0.8 * k * k, 15.4 + 6.2 * up);
        let mid = from.lerp(end, 0.5) + v(0.0, 1.5, 0.6);
        let r = cfg.pick(0.62, 0.68) - 0.02 * (i % 2) as f64;
        o.push(add(curve(&[from + v(0.5 * k, -0.6, 0.0), mid, end], &[0.85, r + 0.08, r]), 0.15));
        // the plume rolls forward into a scroll
        let fwd = v(0.0, -1.0, 0.0);
        let side = if k < -0.01 { -1.0 } else { 1.0 };
        let c = end + fwd * 1.05;
        o.push(scroll(cfg, c, M3([-fwd, UP, (-fwd).cross(UP)]), 1.05, 1.45, 1.0, cfg.pick(0.5, 0.56)));
        o.push(add(Cone(c, end + v(0.05 * side, 0.0, 0.0), cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.05));
    }
    // two sickles that hang down on both sides
    for s in [-1.0, 1.0] {
        let line = [from + v(0.6 * s, 0.0, -0.5), at(2.6 * s, 7.2, 14.6), at(4.2 * s, 8.4, 12.4), at(5.0 * s, 8.2, 9.8)];
        o.push(add(curve(&line, &[0.8, 0.68, 0.6, 0.55]), 0.15));
        let c = at(5.0 * s, 7.2, 9.8);
        o.push(scroll(cfg, c, M3([v(0.0, 1.0, 0.0), -UP, v(-1.0, 0.0, 0.0)]), 1.0, 1.4, 1.0, cfg.pick(0.46, 0.52)));
    }
    o
}

/// Beak on the fish, wattles, and a crest of three scrolls.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = vec![add(l.ell([0.0, 0.0, 0.2], [1.3, 1.65, 1.4]), 0.35)];
    o.push(add(l.tube(&[[0.0, -1.1, 0.45], [0.0, -2.2, 0.35], [0.0, -3.0, -0.3], [0.0, -3.15, -0.95]], &[0.78, 0.62, 0.46, cfg.pick(0.28, 0.46)]), 0.12));
    o.push(add(l.cone([0.0, -1.1, -0.45], [0.0, -2.5, -1.15], 0.6, cfg.pick(0.34, 0.46)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.92, -0.75, 0.55], 0.46), 0.03));
        o.push(add(hoop(l.p(s * 1.08, -0.85, 0.55), l.dir(s, -0.35, 0.0), 0.62, cfg.pick(0.22, 0.34)), 0.05));
        o.push(add(l.ell([s * 0.42, -1.15, -1.55], [0.42, 0.45, 0.9]), 0.1));
        // scroll over the ear, a leaf behind it
        let m = M3([l.dir(0.0, 1.0, 0.0), l.dir(0.0, 0.0, 1.0), l.dir(1.0, 0.0, 0.0)]);
        o.push(scroll(cfg, l.p(s * 1.22, 0.55, 0.2), m, 0.72, 1.3, 1.0, cfg.pick(0.27, 0.4)));
        o.push(add(l.tube(&[[s * 0.8, 1.0, 0.0], [s * 1.0, 2.1, 0.5], [s * 0.9, 2.7, 1.5]], &[0.55, 0.5, cfg.pick(0.28, 0.46)]), 0.12));
    }
    let m = M3([l.dir(0.0, 1.0, 0.0), l.dir(0.0, 0.0, 1.0), l.dir(1.0, 0.0, 0.0)]);
    for (y, z, r) in [(-0.95, 2.25, 0.8), (0.35, 2.85, 1.05), (1.65, 2.35, 0.85)] {
        o.push(add(l.cone([0.0, 0.7 * y, 0.9], [0.0, y + r, z], 0.5, cfg.pick(0.42, 0.5)), 0.12));
        o.push(scroll(cfg, l.p(0.0, y, z), m, r, 1.5, 1.0, cfg.pick(0.42, 0.5)));
        o.push(add(l.sphere([0.0, y, z], cfg.pick(0.4, 0.5)), 0.05));
    }
    // the fish, held across the beak
    let c = l.p(0.0, -2.55, -0.55);
    o.extend(fish(cfg, &Local(c + v(0.5, 0.0, 0.0), rot(0.0, 8.0, 0.0) * rot(0.0, 0.0, -90.0), 0.95), 0.7));
    o.push(add(Sphere(c, 0.72), 0.1));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(l.sphere([s * 0.42, -1.75, 0.85], 0.15), 0.04)); // nostrils
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r_top = base_dims(DIAM).2;
    let mut ops = vec![ground(r_top, 0.8, |_, _| 0.15)];
    ops.extend(umbrella(cfg));
    ops.extend(bird(cfg));
    ops.extend(plumes(cfg));
    ops.extend(head(cfg));
    let top = head_frame().p(0.0, 0.0, 1.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.1), DIAM)?, &[("top", top)])
}
