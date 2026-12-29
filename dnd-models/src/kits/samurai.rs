//! Warriors of the Japan-Inspired Village, for Rust figures (Sworn Retainer, Castle Lord, Checkpoint Officer; no Python
//! original): armor of laced rows of small plates, helmet, swords in the sash, pleated trousers, topknot, and a sparrow.
use crate::geom::{basis, linspace, smoothstep, v, M3, UP, V3};
use crate::kits::city::combed;
use crate::kits::folk::{curve, grip, hoop, mix, shell, two_bone, Disc, Gown, Local};
use crate::kits::kimono::{collar, sandal};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{union, Cfg};
use std::f64::consts::{PI, TAU};

const SIDES: [f64; 2] = [-1.0, 1.0];

/// Relief of rows of small plates by angle and height, for the folds of a `Gown`: each row stands out at its lower edge.
/// n: number of cords round the body (a whole number).
pub fn lames(cfg: &Cfg, n: f64) -> impl Fn(f64, f64) -> f64 + Copy + Send + Sync + 'static {
    let (pitch, amp) = cfg.choose((0.95, 0.2), (1.5, 0.26));
    let lace = cfg.pick(0.08, 0.0);
    move |a, z| {
        let u = (z / pitch).rem_euclid(1.0);
        amp * (1.0 - u).min(6.0 * u) + lace * (n * a).cos().max(0.0)
    }
}

/// Trunk in armor: the robe with its crossed collars, the cuirass with its shoulder straps, two turns of a sash. t: from the
/// pelvis up, shoulders at (2.7, 0.1, 7.6), neck at 8.9.
pub fn cuirass(cfg: &Cfg, t: &Local) -> Vec<Op> {
    let robe = Gown {
        rows: vec![[3.0, 2.3, 1.8, 0.0, 0.0], [6.2, 2.5, 1.75, 0.0, 0.0], [7.9, 2.15, 1.5, 0.0, 0.15], [8.9, 1.2, 1.05, 0.0, 0.2]],
        folds: |_: f64, _: f64| 0.0,
        frame: *t,
    };
    let g = Gown {
        rows: vec![[0.4, 2.7, 2.25, 0.0, 0.0], [2.2, 2.65, 2.2, 0.0, 0.0], [4.6, 2.95, 2.3, 0.0, 0.0], [6.2, 2.85, 2.15, 0.0, 0.0], [7.2, 2.35, 1.75, 0.0, 0.05]],
        folds: lames(cfg, 24.0),
        frame: *t,
    };
    let mut o = collar(cfg, &robe, 8.6, 1.9);
    o.insert(0, add(robe, 0.1));
    o.insert(1, add(t.cone([-2.4, 0.1, 7.6], [2.4, 0.1, 7.6], 1.2, 1.2), 0.4));
    // plain plate over the breast and the back, its rolled edge
    let r = cfg.pick(0.34, 0.46);
    let edges = [0.0, 180.0].map(|m| curve(&g.line(&[-64.0, -40.0, -14.0, 14.0, 40.0, 64.0].map(|d| (m + d, 7.0)), 0.0), &[r]));
    let sash = [0.75, 1.4].map(|z| g.band(-180.0, 180.0, z, 0.12, cfg.pick(0.42, 0.5)));
    let (k, n) = g.on(-24.0, 1.1, 0.55);
    o.push(add(g, 0.05));
    o.extend(edges.map(|e| add(e, 0.08)));
    o.extend(sash.map(|e| add(e, 0.05)));
    // knot of the sash and its two ends
    o.push(add(Ellipsoid(k, v(0.62, 0.45, 0.55), basis(UP, n)), 0.08));
    for x in [-0.35, 0.45] {
        let q = |x: f64, z: f64| k + t.r * v(x, 0.0, z) + n * 0.1;
        o.push(add(curve(&[k, q(x, -1.1), q(1.4 * x, -2.4)], &[cfg.pick(0.34, 0.5)]), 0.1));
    }
    for s in SIDES {
        o.push(add(t.tube(&[[s * 1.45, -2.0, 6.6], [s * 1.75, -1.35, 8.2], [s * 1.8, 0.2, 8.95], [s * 1.7, 1.6, 7.9], [s * 1.5, 2.0, 6.6]], &[cfg.pick(0.46, 0.55)]), 0.06));
        o.push(add(t.sphere([s * 1.5, -2.3, 6.9], cfg.pick(0.34, 0.46)), 0.05)); // toggle
    }
    o
}

/// Skirt of the armor in seven panels, from the sash down to `low` (negative). It is solid: the thighs come out of it.
pub fn tassets(cfg: &Cfg, t: &Local, low: f64) -> Vec<Op> {
    let k = -low / 3.2;
    let g = Gown {
        rows: vec![[low, 3.85, 3.5, 0.0, 0.0], [-1.0 * k, 3.15, 2.85, 0.0, 0.0], [0.9, 2.6, 2.2, 0.0, 0.0]],
        folds: lames(cfg, 30.0),
        frame: *t,
    };
    let gaps: Vec<_> = [-26.0, 26.0, -78.0, 78.0, -130.0, 130.0, 180.0].iter()
        .map(|&a| curve(&g.line(&[(a, low - 0.2), (a, -1.4 * k), (a, -0.2)], 0.12), &[cfg.pick(0.34, 0.45), cfg.pick(0.28, 0.38), 0.12])).collect();
    let mut o = vec![add(g, 0.05)];
    o.extend(gaps.into_iter().map(|c| sub(c, 0.08)));
    o
}

/// Hanging plate of laced rows (shoulder, thigh): in the frame l it hangs from z = 0 to -h, 2 w wide along y, bowed round
/// what lies under it, its outer face toward +x.
pub fn plate(cfg: &Cfg, l: &Local, w: f64, h: f64) -> Vec<Op> {
    let l = *l;
    let th = cfg.pick(0.36, 0.48);
    let rows = lames(cfg, 1.0);
    let lace = cfg.pick(0.08, 0.0);
    let bow = 0.17;
    let f = move |p: V3| {
        let q = l.local(p);
        let x = q[0] + bow * q[1] * q[1];
        // the relief is on the outer face only
        let relief = if x > 0.0 { rows(0.5 * PI, q[2]) + lace * (TAU * q[1] / 0.8).cos().max(0.0) } else { 0.0 };
        smax((x.abs() - th - relief) * 0.8, (q[1].abs() - w).max((q[2]).max(-h - q[2])), 0.15) * l.s
    };
    let e = l.r.extent(v(1.1 + 0.5 * bow * w * w, w + 0.2, 0.5 * h + 0.2) * l.s);
    let c = l.p(-0.5 * bow * w * w, 0.0, -0.5 * h);
    let r = cfg.pick(0.34, 0.46);
    let rail: Vec<[f64; 3]> = linspace(-w, w, 7).map(|y| [0.1 - bow * y * y, y, -0.1]).collect();
    vec![add(Func(f, c - e, c + e), 0.05), add(l.tube(&rail, &[r]), 0.06)]
}

/// Shoulder plate on an upper arm: hangs from the shoulder toward the elbow, its face toward `out`.
pub fn shoulder_plate(cfg: &Cfg, sh: V3, e: V3, out: V3, s: f64) -> Vec<Op> {
    let z = (sh - e).unit();
    let x = out.perp(z).unit();
    let mut o = plate(cfg, &Local(sh + z * (0.95 * s) + x * (1.25 * s), M3([x, z.cross(x), z]), s), 1.75, 3.9);
    // the cord that ties it to the strap
    o.push(add(Cone(sh + z * (0.7 * s) + x * (1.2 * s), sh + z * (1.0 * s) - x * (0.4 * s), 0.42 * s, 0.42 * s), 0.12));
    o
}

/// Elbow and wrist of an arm whose hand is closed round a rod of radius rh at c, the thumb toward `up`; side: 1 for the left
/// arm, -1 for the right one. k: scale (1: 8 mm long). Returns shoulder, elbow and wrist, and the hand.
#[allow(clippy::too_many_arguments)]
pub fn grasp(cfg: &Cfg, sh: V3, c: V3, up: V3, rh: f64, side: f64, k: f64, pole: V3) -> ([V3; 3], Vec<Op>) {
    let axis = up.unit() * side;
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..6 {
        f = f.perp(axis).unit();
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * (1.15 * k) + out * (rh + 0.25 * k), 4.1 * k, 3.9 * k, pole);
        f = (w - e).unit();
    }
    let mut o = vec![add(Cone(w, c + out * (rh + 0.4 * k), 0.6 * k, 0.55 * k), 0.15)];
    o.extend(grip(cfg, c, axis, out, rh, k, side));
    ([sh, e, w], o)
}

/// Padded sleeve with splints along the forearm and a round plate on the elbow. out: where the back of the forearm looks.
pub fn armored_arm(cfg: &Cfg, [sh, e, w]: [V3; 3], out: V3, s: f64) -> Vec<Op> {
    let d = (w - e).unit();
    let x = out.perp(d).unit();
    let y = d.cross(x);
    let mut o = vec![
        add(union![0.5 * s; Sphere(sh, 1.3 * s), Cone(sh, e, 1.25 * s, 1.05 * s)], 0.3),
        add(Cone(e, w, 1.0 * s, 0.68 * s), 0.12),
        add(Ellipsoid(e + (sh - e).unit().lerp(d, 0.5).unit() * -0.45 * s, v(0.85, 0.85, 0.75) * s, basis(d, x)), 0.1),
    ];
    let r = cfg.pick(0.27, 0.42);
    for a in cfg.choose(vec![-64.0, -32.0, 0.0, 32.0, 64.0], vec![-48.0, 0.0, 48.0]) {
        let (n, c) = f64::to_radians(a).sin_cos();
        let u = x * c + y * n;
        o.push(add(Cone(mix(e, w, 0.24) + u * (0.92 * s), mix(e, w, 0.88) + u * (0.72 * s), r, r), 0.05));
    }
    for (t, q) in [(0.2, 0.96), (0.9, 0.72)] {
        o.push(add(hoop(mix(e, w, t), d, q * s, cfg.pick(0.3, 0.42)), 0.05));
    }
    o
}

/// Foot in a split-toed sock and straw sandal under the ankle a, which is 1.3 over the ground.
pub fn foot(cfg: &Cfg, a: V3, fwd: V3) -> Vec<Op> {
    let f = fwd.with_z(0.0).unit();
    let g = v(a[0], a[1], a[2] - 1.35) + f * 0.75;
    sandal(cfg, &Local(g, M3([(f * -1.0).cross(UP), f * -1.0, UP]), 1.15), true)
}

/// Leg in baggy trousers with a shin guard of splints, and its foot. fwd: where the toes point, pole: where the knee points.
pub fn armored_leg(cfg: &Cfg, hip: V3, ankle: V3, fwd: V3, pole: V3) -> (Vec<Op>, V3) {
    let (k, a) = two_bone(hip, ankle, 3.9, 4.1, pole);
    let d = (a - k).unit();
    let x = fwd.perp(d).unit();
    let y = d.cross(x);
    let mut o = vec![
        add(union![0.8; Cone(hip, k, 1.7, 1.45), Sphere(mix(k, a, 0.14), 1.42)], 0.35),
        add(Cone(mix(k, a, 0.2), a, 1.12, 0.82), 0.12),
        add(Ellipsoid(mix(k, a, 0.16) + x * 0.95, v(0.95, 0.6, 1.0), basis(d, x)), 0.1), // knee plate
    ];
    // folds of the cloth above the knee
    let h = (k - hip).unit();
    for (i, n) in [x, (x + y).unit(), (x - y).unit()].into_iter().enumerate() {
        let n = n.perp(h).unit();
        let q = |t: f64, r: f64| mix(hip, k, t) + n * r;
        o.push(sub(curve(&[q(0.35, 1.68), q(0.62, 1.64) + y * (0.2 * (i as f64 - 1.0)), q(0.9, 1.55)], &[0.1, cfg.pick(0.22, 0.28), 0.1]), 0.18));
    }
    let r = cfg.pick(0.28, 0.42);
    for t in cfg.choose(vec![-70.0, -35.0, 0.0, 35.0, 70.0], vec![-55.0, 0.0, 55.0]) {
        let (n, c) = f64::to_radians(t).sin_cos();
        let u = x * c + y * n;
        o.push(add(Cone(mix(k, a, 0.32) + u * 1.0, mix(k, a, 0.94) + u * 0.8, r, r), 0.05));
    }
    for (t, q) in [(0.46, 1.04), (0.8, 0.9)] {
        o.push(add(hoop(mix(k, a, t), d, q, cfg.pick(0.27, 0.4)), 0.05));
    }
    o.extend(foot(cfg, a, fwd));
    (o, k)
}

/// Sword worn in the sash with its edge up: the guard at g, the scabbard along d.
pub struct Sword {
    pub g: V3,
    pub d: V3,
    /// Length of the grip and of the scabbard.
    pub hilt: f64,
    pub sheath: f64,
    /// How far the blade is out of the scabbard.
    pub drawn: f64,
}

impl Sword {
    /// Point on its middle line, `s` from the guard toward the tip; the line is a little curved.
    pub fn at(&self, s: f64) -> V3 {
        self.g + self.d.unit() * s - UP.perp(self.d.unit()) * (0.007 * s * s)
    }
}

/// Radius of the scabbard and of the grip.
pub fn haft(cfg: &Cfg) -> f64 {
    cfg.pick(0.52, 0.62)
}

pub fn sword(cfg: &Cfg, w: &Sword) -> Vec<Op> {
    let d = w.d.unit();
    let r = haft(cfg);
    let line = |a: f64, b: f64| linspace(a, b, 7).map(|s| w.at(s)).collect::<Vec<_>>();
    let mut o = vec![add(curve(&line(w.drawn, w.sheath), &[r, r, 0.92 * r]), 0.04), add(curve(&line(0.0, -w.hilt), &[0.9 * r, 0.86 * r, 0.95 * r]), 0.04)];
    // mouth and end of the scabbard, the knob its cord is tied to
    o.push(add(Disc(w.at(w.drawn), w.at(w.drawn + 0.5), r + 0.1, 0.1), 0.03));
    o.push(add(Disc(w.at(w.sheath - 0.3), w.at(w.sheath + 0.35), r + 0.06, 0.2), 0.04));
    if w.drawn > 0.0 {
        // blade: a flat bar with a sharp upper side
        let (c, u) = (w.at(0.5 * w.drawn), UP.perp(d));
        o.push(add(Cuboid(c, v(cfg.pick(0.26, 0.4), 0.46, 0.5 * w.drawn + 0.3), 0.1, basis(d, u)), 0.02));
    }
    let g = cfg.pick(0.24, 0.36);
    o.push(add(Disc(w.at(-g), w.at(g), 1.12, 0.12), 0.03));
    o.push(add(hoop(w.at(0.0), d, 1.02, g + 0.06), 0.04));
    // wrapped grip and its cap
    if cfg.fdm {
        for t in [0.3, 0.55, 0.8] {
            o.push(add(hoop(w.at(-t * w.hilt), d, 0.9 * r, 0.24), 0.05));
        }
    } else {
        let m = basis(d, UP);
        for s in SIDES {
            let turns = w.hilt / 1.5;
            let q: Vec<V3> = linspace(0.1, 0.94, 49).map(|t| {
                let a = s * TAU * turns * t;
                w.at(-t * w.hilt) + (m.0[0] * a.sin() + m.0[1] * a.cos()) * (0.94 * r)
            }).collect();
            o.push(add(crate::sdf::Tube::new(&q, &[0.15; 49], true), 0.04));
        }
    }
    o.push(add(Ellipsoid(w.at(-w.hilt), v(r + 0.1, r + 0.1, 0.45), basis(d, UP)), 0.04));
    o
}

/// Wide pleated trousers down to the ground in the frame b (origin on the ground), with the feet; the waist is 9.2 high.
pub fn pleated_trousers(cfg: &Cfg, b: &Local) -> Vec<Op> {
    let (pleats, deep) = cfg.choose((16.0, 0.2), (11.0, 0.26));
    let g = Gown {
        rows: vec![[0.7, 3.5, 2.75, 0.0, 0.1], [3.0, 3.2, 2.5, 0.0, 0.05], [6.0, 2.75, 2.2, 0.0, 0.0], [8.2, 2.4, 2.0, 0.0, 0.0], [9.2, 2.3, 1.9, 0.0, 0.0]],
        folds: move |a: f64, z: f64| {
            let w = (pleats * a + 0.25 * (0.5 * z).sin()).cos();
            deep * w.abs().powf(0.7) * w.signum() * ((9.6 - z) / 5.5).clamp(0.2, 1.0)
        },
        frame: *b,
    };
    let split: Vec<_> = [(0.0, 5.6), (180.0, 4.6)].map(|(a, z)| curve(&g.line(&[(a, 0.6), (a, 2.4), (a, z)], 0.15), &[cfg.pick(0.65, 0.8), 0.5, 0.15])).into();
    let hem = g.band(0.0, 360.0, 0.9, -0.1, cfg.pick(0.3, 0.45));
    let mut o = Vec::new();
    for s in SIDES {
        o.push(add(b.cone([s * 1.6, 0.2, 0.0], [s * 1.5, 0.1, 3.0], 1.3, 1.4), 0.3));
        o.extend(foot(cfg, b.p(s * 1.55, -1.5, 1.3), b.dir(s * 0.2, -1.0, 0.0)));
    }
    o.push(add(g, 0.1));
    o.extend(split.into_iter().map(|c| sub(c, 0.2)));
    o.push(add(hem, 0.12));
    o
}

/// Hair combed back into a tail that is folded forward over the crown, on a head of `folk::face`.
pub fn topknot(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = combed(cfg, l, [0.0, 1.75, 1.6], 98.0);
    o.push(add(l.tube(&[[0.0, 1.6, 1.6], [0.0, 1.8, 2.6]], &[0.6, 0.5]), 0.12));
    o.push(add(hoop(l.p(0.0, 1.75, 2.45), l.dir(0.0, 0.1, 1.0), 0.5, cfg.pick(0.26, 0.36)), 0.04));
    for x in cfg.choose(vec![-0.36, 0.0, 0.36], vec![-0.26, 0.26]) {
        o.push(add(l.tube(&[[0.5 * x, 1.8, 2.5], [x, 1.65, 3.2], [1.1 * x, 0.8, 3.35], [1.3 * x, -0.3, 2.95]], &[0.4, 0.46, 0.48, cfg.pick(0.36, 0.5)]), 0.06));
    }
    o
}

/// Helmet on a head in the frame l: ridged bowl with a peak, turned-back wings and a neck guard of laced rows. `full`: nobody
/// wears it, its inside is filled.
pub fn helmet(cfg: &Cfg, l: &Local, full: bool) -> Vec<Op> {
    let l = *l;
    let ridge = cfg.pick(0.12, 0.16);
    let n = cfg.pick(8.0, 5.0);
    let bowl = move |p: V3| {
        let q = l.local(p);
        let d = (v(q[0] / 2.4, (q[1] - 0.25) / 2.55, (q[2] - 0.65) / 2.35).len() - 1.0) * 2.35;
        let r = q[0].hypot(q[1] - 0.25);
        let lift = ridge * (n * q[0].atan2(0.25 - q[1])).cos().abs().powi(8) * smoothstep(0.3, 1.0, r);
        smax(d - lift, 0.7 - q[2], 0.12) * 0.85 * l.s
    };
    let c = l.p(0.0, 0.25, 1.8);
    let e = l.r.extent(v(2.8, 2.9, 1.6) * l.s);
    let g = Gown {
        rows: vec![[-2.2, 3.55, 3.4, 0.0, 0.35], [-0.8, 3.0, 3.05, 0.0, 0.3], [1.0, 2.35, 2.5, 0.0, 0.25]],
        folds: lames(cfg, 26.0),
        frame: l,
    };
    let half = 62f64.to_radians();
    let front = move |q: V3| (half - q[0].atan2(-q[1]).abs()) * q[0].hypot(q[1]) * 0.8;
    let mut o = vec![add(shell(g, cfg.pick(0.62, 0.85), front), 0.05), add(Func(bowl, c - e, c + e), 0.06)];
    if full {
        o.push(add(l.ell([0.0, 0.3, 0.2], [2.35, 2.45, 1.9]), 0.1));
    }
    // band, peak over the brow, knob on top
    let band: Vec<[f64; 3]> = linspace(-PI, PI, 25).map(|a| [2.4 * a.sin(), 0.25 - 2.55 * a.cos(), 0.85]).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.32, 0.44)]), 0.06));
    let peak: Vec<[f64; 3]> = linspace(-58.0, 58.0, 9).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.6 * s, 0.1 - 2.95 * c, 0.75 - 0.1 * c] }).collect();
    o.push(add(l.tube(&peak, &[cfg.pick(0.3, 0.44), cfg.pick(0.42, 0.52), cfg.pick(0.3, 0.44)]), 0.2));
    o.push(add(l.ell([0.0, 0.25, 3.0], [0.62, 0.62, 0.32]), 0.06));
    o.push(add(l.sphere([0.0, 0.25, 3.3], cfg.pick(0.32, 0.46)), 0.06));
    for s in SIDES {
        // the top row of the guard is turned back beside the face
        o.push(add(l.tube(&[[s * 2.45, -1.45, 0.55], [s * 2.95, -1.75, 0.45], [s * 3.3, -1.5, 0.35]], &[0.5, 0.58, cfg.pick(0.42, 0.52)]), 0.12));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 2.95, -2.25, 0.45], 0.24), 0.05));
        }
    }
    o
}

/// Sparrow sitting on something, its feet at the origin of l, facing -y, 2.2 units high.
pub fn sparrow(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(union![0.35; l.ell([0.0, 0.1, 0.75], [0.78, 1.0, 0.85]), l.sphere([0.0, -0.45, 1.6], 0.62)], 0.1),
        add(l.cone([0.0, -0.9, 1.6], [0.0, -1.45, 1.55], 0.27, cfg.pick(0.14, 0.34)), 0.05),
        add(l.cone([0.0, 0.8, 0.85], [0.0, 2.05, 1.25], 0.42, cfg.pick(0.3, 0.44)), 0.12),
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.62, -0.15, 1.0], [s * 0.36, 1.25, 0.95], 0.42, cfg.pick(0.25, 0.4)), 0.05));
        if !cfg.fdm {
            o.push(add(l.sphere([s * 0.45, -0.85, 1.78], 0.13), 0.02));
        }
    }
    o
}
