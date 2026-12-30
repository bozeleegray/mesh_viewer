//! Plate armor on a body of `pose` (#1060, #1061; no Python original), after the Githyanki Knight: cuirass, tassets, plates on arms
//! and legs, a planted greatsword's parts, a longbow for the back. All sizes follow the scale of the body.
use crate::geom::{v, M3, UP, V3};
use crate::kits::common::Blade;
use crate::kits::folk::{curve, Gown, Local};
use crate::kits::plate;
use crate::kits::pose::{self, Joints};
use crate::kits::sculpt::disc;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;

const FRONT: V3 = v(0.0, -1.0, 0.0);

/// Clothed trunk under breastplate, gorget and belt. Returns the frame of the chest too: the breastplate's front is at about y = -2.9.
pub fn cuirass(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Local) {
    let s = j.s;
    let c = Local(j.chest, j.rc, s);
    let edge = cfg.pick(0.3, 0.44);
    let mut o = pose::torso(j, 0.0, 1.0);
    let rows = [[0.0, 2.95, 2.35, 2.25], [0.3, 3.25, 2.6, 2.45], [0.7, 3.65, 2.8, 2.55], [1.0, 3.3, 2.3, 2.3]].map(|r| [r[0], r[1] * s, r[2] * s, r[3] * s]);
    o.push(add(plate::shell(c.p(0.0, 0.1, -2.7), c.p(0.0, 0.1, 2.9), j.rc * FRONT, &rows, [0.32, 0.25], 0.15, |_, _, _| 0.0), 0.1));
    for x in [-1.0, 1.0] {
        o.push(add(c.tube(&[[x * 2.7, -1.8, 2.2], [x * 1.6, -2.75, 2.0], [0.0, -2.95, 1.7]], &[edge]), 0.06)); // stop rib
        o.push(add(c.tube(&[[x * 2.7, -1.5, -1.9], [x * 1.4, -2.45, -2.3], [0.0, -2.75, -2.4]], &[edge]), 0.06));
    }
    o.push(add(c.cone([0.0, 0.2, 2.6], [0.0, 0.1, 4.4], 1.95, 1.5), 0.1));
    o.push(add(Ring(c.p(0.0, 0.1, 4.35), c.dir(0.0, 0.0, 1.0), 1.42 * s, edge), 0.06));
    (o, c)
}

/// Belt and a skirt of plates down to the thighs. The Gown takes what hangs from the belt (at z = 1.5).
pub fn tassets(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static>) {
    let lames = |a: f64, z: f64| 0.18 * (3.5 * z).sin() - 0.45 * (1.0 - ((3.0 * a).cos().abs() / 0.18).min(1.0)) * ((0.8 - z) / 1.5).clamp(0.0, 1.0);
    let make = || Gown { rows: vec![[-4.0, 3.95, 3.35, 0.0, 0.0], [-1.0, 3.5, 2.75, 0.0, 0.0], [2.2, 2.85, 2.2, 0.0, 0.0]], folds: lames, frame: Local(j.pelvis, j.rp, j.s) };
    let g = make();
    let o = vec![add(make(), 0.25), add(g.band(-180.0, 180.0, 1.5, 0.15, cfg.pick(0.5, 0.6)), 0.08), add(Sphere(g.on(0.0, 1.5, 0.4).0, 0.8), 0.08)];
    (o, g)
}

/// Arm in plate: pauldron, elbow cop, vambrace, cuff. points: with spikes on shoulder and elbow.
pub fn arm(cfg: &Cfg, j: &Joints, s: f64, points: bool) -> Vec<Op> {
    let k = j.s;
    let edge = cfg.pick(0.28, 0.42);
    let (sh, e, w, h) = (j.sh[s], j.elbow[s], j.wrist[s], j.hand[s]);
    let mut o = pose::arm(j, s, 0.96, false);
    let up = (j.rc * v(0.75 * s, 0.0, 1.0) + (sh - e).unit() * 0.4).unit();
    o.push(add(plate::dome(sh - up * (0.1 * k), up, FRONT, v(2.1, 2.2, 1.85) * k, cfg.pick(3.0, 2.0), 0.26, [0.5, 1.7], 0.15), 0.05));
    let out = (e - (sh + h) * 0.5).unit();
    o.push(add(Cone(e.lerp(w, 0.2), e.lerp(w, 0.85), 1.12 * k, 0.92 * k), 0.05));
    o.push(add(Ring(e.lerp(w, 0.22), (w - e).unit(), 1.02 * k, edge), 0.05));
    o.push(add(Sphere(e, 1.24 * k), 0.05));
    o.push(add(Ellipsoid(e + out * (0.5 * k), v(1.0, 1.0, 1.0) * k, M3::ID), 0.15));
    o.push(add(Cone(e.lerp(w, 0.8), w, 1.04 * k, 0.8 * k), 0.05));
    o.push(add(Ring(e.lerp(w, 0.8), (w - e).unit(), 1.02 * k, edge), 0.05));
    if points {
        o.push(add(Cone(e + out * (0.7 * k), e + out * (2.4 * k), 0.62 * k, cfg.pick(0.26, 0.45)), 0.1));
        for y in [-0.9, 0.9] {
            let q = sh + up * (1.2 * k) + j.rc * v(0.5 * s, y, 0.0) * k;
            o.push(add(Cone(q, q + (j.rc * v(0.8 * s, 0.2 * y, 1.0)).unit() * (2.0 * k), 0.6 * k, cfg.pick(0.26, 0.45)), 0.1));
        }
    }
    o
}

/// Leg in plate: cuisse, knee cop, greave, and a sabaton whose sole lies 1.45 (times the scale) below the ankle.
pub fn leg(cfg: &Cfg, j: &Joints, s: f64) -> Vec<Op> {
    let q = j.s;
    let edge = cfg.pick(0.28, 0.42);
    let (hip, k, a, toe) = (j.hip[s], j.knee[s], j.ankle[s], j.toe[s]);
    let mut o = pose::leg(j, s, 0.98);
    o.push(add(Cone(hip.lerp(k, 0.35), hip.lerp(k, 0.88), 1.74 * q, 1.36 * q), 0.08));
    o.push(add(Ring(hip.lerp(k, 0.86), (k - hip).unit(), 1.32 * q, edge), 0.05));
    o.push(add(Sphere(k + toe * (0.15 * q), 1.44 * q), 0.05));
    for x in [-1.0, 1.0] {
        // wing of the knee cop
        o.push(add(Ellipsoid(k + toe.cross(UP) * (1.25 * x * q), v(cfg.pick(0.35, 0.5), 0.95 * q, 0.95 * q), M3([toe.cross(UP), toe, UP])), 0.08));
    }
    let rows = [[0.14, 1.2, 1.35, 1.2], [0.4, 1.25, 1.4, 1.45], [0.95, 0.95, 1.1, 0.95]].map(|r| [r[0], r[1] * q, r[2] * q, r[3] * q]);
    o.push(add(plate::shell(k, a, toe, &rows, [0.25, 0.3], 0.12, |_, _, _| 0.0), 0.05));
    let g = a - UP * (1.45 * q);
    o.push(add(disc(g + toe * (0.2 * q), g + toe * (0.2 * q) + UP * (0.5 * q), 1.05 * q, 1.0 * q, 0.1), 0.2));
    let m = M3([toe.cross(UP), toe, UP]);
    for (i, (d, r)) in [(0.3, 1.12), (1.1, 1.02), (1.9, 0.9), (2.7, 0.72)].into_iter().enumerate() {
        o.push(add(Ellipsoid(g + toe * (d * q) + UP * ((0.55 - 0.08 * i as f64) * q), v(r, 0.85, 1.05 * r) * q, m), 0.04));
    }
    o.push(add(Cone(g + toe * (2.8 * q) + UP * (0.35 * q), g + toe * (3.7 * q) + UP * (0.4 * q), 0.55 * q, cfg.pick(0.34, 0.46)), 0.1));
    o
}

/// Straight sword held at h, its blade along d with the flat side toward n. half: half the length of the grip; blade: length and half width.
pub fn sword(cfg: &Cfg, h: V3, d: V3, n: V3, half: f64, blade: [f64; 2], guard: f64) -> Vec<Op> {
    let d = d.unit();
    let n = n.perp(d).unit();
    let x = d.cross(n);
    let r = cfg.r_haft(0.44);
    let g = h + d * half;
    let [len, w] = blade;
    let mut o = vec![add(rod(h - d * half, g, r), 0.04), add(Sphere(h - d * (half + 0.4), 0.85), 0.08)];
    o.push(add(Blade::new(&[g, g + d * (0.5 * len), g + d * (0.86 * len), g + d * len], &[w, 0.92 * w, 0.75 * w, 0.28], cfg.pick(0.8, 1.1), n), 0.05));
    o.push(add(curve(&[g - x * guard + d * 0.5, g - x * (0.5 * guard), g, g + x * (0.5 * guard), g + x * guard + d * 0.5], &[0.45, 0.42, 0.6, 0.42, 0.45]), 0.06));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(rod(g + d + n * (0.46 * s), g + d * (0.66 * len) + n * (0.46 * s), 0.2), 0.04)); // fuller
        }
    }
    o
}

/// Unstrung longbow slung on the back between a and b; it bends toward `out`.
pub fn bow(cfg: &Cfg, a: V3, b: V3, out: V3) -> Vec<Op> {
    let m = a.lerp(b, 0.5);
    let r = cfg.r_haft(0.4);
    let p = [a - out * 0.5, a.lerp(m, 0.3) + out * 0.5, m + out * 0.9, b.lerp(m, 0.3) + out * 0.5, b - out * 0.5];
    vec![add(curve(&p, &[r, 1.2 * r, 1.45 * r, 1.2 * r, r]), 0.08), add(rod(p[2].lerp(p[1], 0.35), p[2].lerp(p[3], 0.35), 1.75 * r), 0.06)]
}

/// Arrow or javelin from its point p back along d, `len` long; with feathers if `fletched`.
pub fn shaft(cfg: &Cfg, p: V3, d: V3, len: f64, fletched: bool) -> Vec<Op> {
    let d = d.unit();
    let r = cfg.r_haft(0.32);
    let e = p + d * len;
    let mut o = vec![add(rod(p, e, r), 0.05)];
    if fletched {
        let u = UP.cross(d + v(0.013, 0.02, 0.0)).unit();
        for n in [u, d.cross(u)] {
            o.push(add(Blade::new(&[e - d * 2.1, e - d * 1.1, e + d * 0.1], &[0.35, 0.8, 0.7], cfg.pick(0.55, 0.9), n), 0.04));
        }
    }
    o
}
