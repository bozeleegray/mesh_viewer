//! Serpopard, Large, 50 mm base: the long-necked leopard of ancient Egyptian and Mesopotamian art, stalking across a
//! rocky ledge with its neck reared in an S. A rope collar rides at the root of the neck, its snapped leash trails to
//! the ground, and a broken cosmetic palette leans out of the rock. Described in `detailed/serpopard.py`.
//! The figure is modeled in the panther's 25 mm frame and scaled up. x > 0 is its left side.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::beast::cat_head_ops;
use crate::kits::common::{arange, arclen, gradient};
use crate::kits::fur::catmull;
use crate::kits::lion::SCALE;
use crate::kits::panther::{TAIL, stalking};
use crate::kits::parts::rope;
use crate::kits::place::frame;
use crate::kits::quadruped::lion_stance;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Op, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const SEED: u64 = 6363;
const X: V3 = v(1.0, 0.0, 0.0);
const NECK: [V3; 8] = [
    v(0.0, -1.6, 8.6),
    v(0.0, -3.6, 9.3),
    v(0.0, -5.5, 10.9),
    v(-0.1, -6.1, 13.2),
    v(-0.1, -5.1, 15.4),
    v(0.0, -4.4, 17.5),
    v(0.1, -5.2, 19.4),
    v(0.2, -7.0, 20.2),
];
const NECK_R: [f64; 8] = [2.1, 2.0, 1.62, 1.3, 1.12, 1.02, 0.98, 1.0];

/// Center line of the neck and its radii.
fn neck(g: f64) -> (Vec<V3>, Vec<f64>) {
    let (p, u) = catmull(&NECK.map(|q| q + UP * g), 90);
    let at: Vec<f64> = linspace(0.0, 1.0, NECK_R.len()).collect();
    let r = u.iter().map(|&u| interp(u, &at, &NECK_R)).collect();
    (p, r)
}

/// A low raised spot, longer along the coat.
fn spot(p: V3, n: V3, along: V3, r: f64, h: f64) -> Ellipsoid {
    let n = n.unit();
    let a = (along - n * along.dot(n)).unit();
    Ellipsoid(p, v(r, r * 1.3, h), M3([a.cross(n), a, n]))
}

/// Outward direction of the surface near p.
fn outward(f: &Field, p: V3) -> V3 {
    let e = 0.15;
    let d = |q: V3| f.sample(p + q) - f.sample(p - q);
    v(d(v(e, 0.0, 0.0)), d(v(0.0, e, 0.0)), d(v(0.0, 0.0, e))).unit()
}

/// Leopard markings raised on the skin: rosettes on the trunk, spots on the neck and legs, rings on the tail.
fn markings(cfg: &Cfg, f: &mut Field, g: f64) {
    let mut rng = Rng::new(SEED);
    let hgt = cfg.pick(0.12, 0.18);
    let dot = cfg.pick(0.22, 0.3);
    let spine = [[-3.0, 8.8], [-1.2, 8.7], [0.7, 8.7], [2.6, 8.9], [4.4, 8.9], [6.0, 8.7]].map(|[y, z]| v(0.0, y, g + z));
    // rosettes scattered at an even spacing over the back and flanks: center, frame, radius, phase, number of gaps
    let mut rosettes: Vec<(V3, M3, f64, f64, f64)> = Vec::new();
    for _ in 0..900 {
        let t = rng.uniform(0.0, spine.len() as f64 - 1.001);
        let j = t as usize;
        let a = rng.uniform(-112.0, 112.0).to_radians();
        let o = spine[j] + (spine[j + 1] - spine[j]) * (t - j as f64);
        let Some(c) = f.surface_point(o, v(a.sin(), 0.0, a.cos()), 5.0) else {
            continue;
        };
        if rosettes.iter().all(|q| (c - q.0).len() > 1.55) {
            let m = frame(outward(f, c), UP);
            rosettes.push((c, m, rng.uniform(0.46, 0.56), rng.uniform(0.0, 2.0 * PI), rng.integers(2, 4) as f64));
        }
    }
    let w = cfg.pick(0.2, 0.27);
    f.map(|p, d| {
        if d.abs() >= 0.6 {
            return d;
        }
        // flat-topped broken rings, pressed out of the skin so that they follow the body
        let lift = rosettes.iter().fold(0.0f64, |lift, (c, m, r0, ph, gaps)| {
            let q = p - *c;
            if q[0].abs().max(q[1].abs()).max(q[2].abs()) > 1.1 {
                return lift;
            }
            let [a, b, n] = m.inv(q).0;
            if n.abs() >= 0.9 {
                return lift;
            }
            let th = b.atan2(a);
            let ring = ((w - (a.hypot(b) - r0 * (1.0 + 0.12 * (2.0 * th + ph).sin())).abs()) / 0.09).clamp(0.0, 1.0);
            lift.max(ring * (((gaps * th + ph).cos() + 0.8) / 0.25).clamp(0.0, 1.0))
        });
        d - hgt * lift
    });
    // solid spots: neck (back and sides), shoulders, thighs, forearms
    let (p, _) = neck(g);
    let t = gradient(&p);
    for i in (26..86).step_by(5) {
        let w = t[i].unit();
        let back = w.cross(X).unit();
        let back = if back[1] + back[2] < 0.0 { -back } else { back };
        for m in -2..3 {
            let a = 48.0 * m as f64 + if (i / 5) % 2 == 1 { 24.0 } else { 0.0 };
            if a.abs() > 112.0 {
                continue;
            }
            let d = back * a.to_radians().cos() + X * a.to_radians().sin();
            if let Some(c) = f.surface_point(p[i], d, 2.2) {
                f.add(spot(c, d, w, dot * rng.uniform(0.9, 1.25), hgt), 0.05);
            }
        }
    }
    let s = lion_stance(g);
    for (j, sx) in [(s.rf, -1.0), (s.lf, 1.0), (s.rh, -1.0), (s.lh, 1.0)] {
        for (a, b, ts) in [(j[0], j[1], &[0.3, 0.6, 0.9][..]), (j[1], j[2], &[0.3, 0.62])] {
            for t in ts {
                for yaw in [-50.0f64, 0.0, 50.0] {
                    let (sin, cos) = yaw.to_radians().sin_cos();
                    let o = a + (b - a) * (t + rng.uniform(-0.08, 0.08));
                    let Some(c) = f.surface_point(o, v(sx * cos, sin, 0.0), 3.2) else {
                        continue;
                    };
                    if c[2] > g + 2.4 && c[0].abs() > 1.2 {
                        f.add(spot(c, outward(f, c), b - a, dot * rng.uniform(0.85, 1.15), hgt), 0.05);
                    }
                }
            }
        }
    }
    // closed rings towards the tip of the tail
    let (tail, _) = catmull(&TAIL.map(|q| q + UP * g), 200);
    for q in [0.72, 0.79, 0.86, 0.925] {
        let i = (q * 199.0) as usize;
        let ax = (tail[i + 1] - tail[i - 1]).unit() * 0.22;
        let r = (-f.sample(tail[i])).max(0.4) + 0.12;
        f.add(Tube::new(&[tail[i] - ax, tail[i] + ax], &[r, r], false), 0.15);
    }
}

/// Broad overlapping belly scutes up the front of the neck.
fn scutes(cfg: &Cfg, f: &mut Field, g: f64) {
    let (p, r) = neck(g);
    let (t, s) = (gradient(&p), arclen(&p));
    for q in arange(5.6, s[s.len() - 1] - 1.0, cfg.pick(0.62, 0.85)) {
        let i = s.partition_point(|x| *x < q);
        let w = t[i].unit();
        let front = -w.cross(X).unit();
        let front = if front[1] + front[2] > 0.0 { -front } else { front };
        // a shallow lens across the throat, its upper edge tucked under the next one
        let tilt = (w + front * 0.28).unit();
        let c = p[i] + front * (r[i] * 0.42);
        f.add(Ellipsoid(c, v(r[i] * 0.8, r[i] * 0.7, 0.34), M3([X, tilt.cross(X), tilt])), 0.06);
    }
}

/// Collar and snapped leash.
fn leash(cfg: &Cfg, g: f64) -> Vec<Op> {
    let r = cfg.pick(0.27, 0.34);
    let (p, rn) = neck(g);
    let i = 34;
    let y = gradient(&p)[i].unit().cross(X);
    let around = rn[i] + r * 0.55;
    let ring: Vec<V3> = linspace(0.0, 2.0 * PI, 33).map(|a| p[i] + (X * a.cos() + y * a.sin()) * around).collect();
    let mut ops = rope(&ring, r);
    let front = if y[1] < 0.0 { y } else { -y };
    let k = p[i] + (front + X * 0.75).unit() * (around + 0.2);
    ops.push(add(Ellipsoid(k, v(0.52, 0.5, 0.55), M3::ID), 0.08)); // knot
    ops.push(add(Tube::new(&[k, k + v(0.45, -0.25, 0.35), k + v(0.75, -0.3, 0.05)], &[r, r, r * 0.9], false), 0.08));
    let way = [
        k,
        v(k[0] + 0.45, k[1] - 0.7, g + 8.4),
        v(k[0] + 1.3, k[1] - 0.9, g + 4.2),
        v(3.4, -7.7, g + 0.9),
        v(4.6, -7.6, g + 0.25),
        v(6.2, -6.2, g + 0.25),
        v(6.3, -4.6, g + 0.25),
    ];
    let (fall, _) = catmull(&way, 70);
    ops.push(add(Tube::new(&fall, &[r * 0.62; 70], false), 0.05));
    ops.extend(rope(&fall, r));
    let e = fall[69];
    let d = (e - fall[66]).unit();
    for a in [-38.0, 0.0, 38.0] {
        // frayed end
        let dd = rot(0.0, 0.0, a) * d;
        let rs = [0.2, 0.17, 0.13].map(|r| cfg.r_feature(r));
        ops.push(add(Tube::new(&[e, e + dd * 0.55, e + dd * 1.05 + v(0.0, 0.0, -0.08)], &rs, false), 0.08));
    }
    ops
}

/// The panther's head with rounded ears, its cheeks run back into the neck, and the neck itself.
fn head(cfg: &Cfg, c: V3, r: M3, g: f64) -> (Vec<Op>, Vec<Op>) {
    let (mut body, mut det) = cat_head_ops(cfg, c, r, 1.0, 24.0);
    body.push(add(Ellipsoid(c + r * v(0.0, 0.55, -0.4), v(1.4, 1.15, 0.95), r), 0.7));
    let (p, rn) = neck(g);
    body.push(add(Tube::new(&p, &rn, true), 0.9));
    body.push(add(Ellipsoid(v(0.0, -4.45, g + 9.2), v(1.7, 1.75, 2.3), rot(8.0, 0.0, 0.0)), 1.0)); // brisket, filled up into the neck
    body.push(add(Ellipsoid(v(0.0, -3.9, g + 7.0), v(1.6, 1.5, 1.6), M3::ID), 1.0)); // and down between the forelegs
    for sx in [-1.0, 1.0] {
        let m = r * rot(-12.0, sx * 28.0, sx * 24.0);
        let o = c + r * v(sx * 1.02, 0.35, 1.05);
        let t = cfg.pick(0.26, 0.36);
        det.push(add(Ellipsoid(o, v(0.62, t, 0.72), m), 0.22));
        det.push(sub(Ellipsoid(o + m * v(0.0, -t * 1.05, 0.08), v(0.4, t * 0.75, 0.46), m), 0.08));
    }
    (body, det)
}

/// A broken cosmetic palette leaning out of the rock: a shield-shaped slab with a raised rim and a round grinding well.
fn palette(cfg: &Cfg, h: f64) -> Result<Manifold> {
    let c = v(12.6, -13.2, h + 1.9);
    let n = v(0.1, -0.72, 0.62).unit(); // the face looks out over the front edge
    let up = v(0.35, 0.55, 0.75).unit();
    let up = (up - n * up.dot(n)).unit();
    let m = M3([up.cross(n), up, n]);
    let slab = move |p: V3| {
        let [u, v, w] = m.inv(p - c).0;
        let half = 3.4 - 0.05 * (v - 2.0).powi(2); // narrowing to the foot
        let side = (u.abs() - half).max(v.abs() - 4.6);
        let broken = 0.75 * v + 0.66 * u - 3.3 + 0.3 * (2.6 * (u - v)).sin(); // the snapped upper corner
        let r = u.hypot(v + 0.2);
        let well = smax(r - 1.25, 0.35 - w, 0.15);
        let sunk = smax((side + 0.55).max(1.85 - r), 0.5 - w, 0.12); // inside the rim and round the well's ring
        smax(smax(smax(side.max(broken), w.abs() - 0.75, 0.2), -well, 0.1), -sunk, 0.1) * 0.9
    };
    let mut f = Field::new(c - V3::splat(6.2), c + V3::splat(6.2), cfg.vox(0.1));
    f.add(Func(slab, c - V3::splat(6.0), c + V3::splat(6.0)), 0.0);
    for (a, b) in [(-2.0, 2.0), (2.0, 1.3), (-1.7, -2.6), (1.7, -2.6)] {
        // worn relief figures in the sunk field
        let o = c + m * v(a, b, 0.5);
        f.add(Ellipsoid(o, v(0.42, 0.85, 0.28), m * rot(0.0, 0.0, 20.0 * a)), 0.1);
        f.add(Sphere(o + m * v(0.1 * a, 1.0, 0.0), 0.36), 0.1);
    }
    f.add(Ellipsoid(v(c[0], c[1] + 0.6, h), v(4.4, 3.0, 1.0), M3::ID), 0.5); // rock and silt banked against it
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (h, h50) = (base_dims(25.0).1, base_dims(50.0).1);
    let fine = &cfg.before_scaling(SCALE);
    let g = h + 0.15;
    let mut s = lion_stance(g);
    s.head = v(0.25, -8.1, g + 20.3);
    s.head_r = rot(14.0, 0.0, 10.0);
    let (fig, _) = stalking(fine, SEED, &s, head(fine, s.head, s.head_r, g), |f| {
        scutes(fine, f, g);
        markings(fine, f, g);
        f.apply_ops(&leash(fine, g));
    })?;
    let fig = fig.scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50 - SCALE * h);
    let m = textured_base(50.0, Style::Rocky, SEED, cfg)?.union(&palette(cfg, h50)?).union(&fig);
    Ok(Built { info: vec![("head_top", (s.head[2] + 1.3 - h) * SCALE)], ..m.into() })
}
