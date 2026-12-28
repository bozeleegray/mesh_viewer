//! Xiezhi, Large, 50 mm base: the righteous one-horned beast of Chinese legend, which can tell right from
//! wrong, rams the guilty party with its horn and devours corrupt officials. Its image became the badge of the
//! censors and the name of the judicial hat. Here it stamps an official's strongbox of bribes to pieces and lowers
//! its horn at whoever ran.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, frame, interp, linspace, modulo, rot, v};
use crate::kits::boar::hoof_ops;
use crate::kits::common::{arclen, gradient};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

/// A flame-shaped lock from p along d, its pointed end carried by `bend`.
fn lock(cfg: &Cfg, p: V3, d: V3, bend: V3, ln: f64, r: f64) -> Tube {
    let d = d.unit();
    limb(
        &[p - d * 0.6, p + d * ln * 0.35, p + d * ln * 0.72 + bend * 0.4, p + d * ln + bend],
        &[r, r * 1.1, r * 0.75, cfg.pick(0.38, 0.56)],
        3,
    )
}

/// A spiral curl of hair lying on the surface at p (normal n).
fn curl(p: V3, n: V3, up: V3, rr: f64, sg: f64) -> Tube {
    let n = n.unit();
    let u = up.cross(n).unit();
    let vv = n.cross(u);
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for t in linspace(0.0, 1.0, 15) {
        let a = sg * (0.6 + 3.5 * PI * t);
        let r = rr * (1.0 - 0.86 * t);
        pts.push(p + (u * a.cos() + vv * a.sin()) * r + n * (0.1 + 0.55 * t * rr * 0.6));
        rs.push(0.46 * rr / 1.4 + 0.06);
    }
    Tube::new(&pts, &rs, true)
}

/// Square-holed cash coin with a raised rim.
fn coin(cfg: &Cfg, c: V3, mm: M3, r: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let t = cfg.pick(0.34, 0.52);
    let fn_ = move |p: V3| {
        let [u, vv, w] = mm.inv(p - c).0;
        let q = (u * u + vv * vv).sqrt();
        let hole = 0.34 - u.abs().max(vv.abs());
        let rim = if q > r - 0.3 || hole > -0.2 { 0.1 } else { 0.0 };
        let body = (q - r).max(w.abs() - t - rim + 0.08);
        cfg.choose(body.max(hole), body)
    };
    Func(fn_, c - V3::splat(r) - V3::splat(0.4), c + V3::splat(r) + V3::splat(0.4))
}

/// Boat-shaped silver ingot.
fn ingot(c: V3, a: f64, s: f64) -> Vec<Op> {
    let mm = rot(0.0, 0.0, a);
    let mut ops = vec![
        add(Ellipsoid(c, v(1.7, 1.0, 0.7) * s, mm), 0.0),
        add(Ellipsoid(c + v(0.0, 0.0, 0.55 * s), v(0.75, 0.62, 0.6) * s, mm), 0.15),
    ];
    for e in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(c + mm * v(e * 1.4, 0.0, 0.6) * s, v(0.62, 0.9, 0.5) * s, mm * rot(0.0, -e * 35.0, 0.0)), 0.3));
    }
    ops
}

/// Overlapping scales on the trunk behind the mane, plates underneath, fading into the legs.
/// pp: the axis from the neck to past the rump, up: its upper side.
fn scales(f: &mut Field, pp: &[V3], up: &[V3], y0: f64, zlo: f64) {
    let tt = gradient(pp).iter().map(|t| t.unit()).collect::<Vec<_>>();
    let s = arclen(pp);
    f.ripple(0.7, |x| {
        if x[1] <= y0 - 1.5 || x[2] <= zlo - 2.0 {
            return 0.0;
        }
        let far = |i: usize| (x - pp[i]).dot(x - pp[i]);
        let j = (1..pp.len()).fold(0, |a, b| if far(b) < far(a) { b } else { a });
        let vv = x - pp[j];
        let along = vv.dot(tt[j]);
        let sv = s[j] + along;
        let phi = vv.dot(tt[j].cross(up[j])).atan2(vv.dot(up[j]));
        let (u, w) = (sv / 1.75, phi / (2.0 * PI) * 18.0);
        let (mut best, mut second, mut lip) = (9.0, 9.0, 0.0);
        for dr in [-1.0, 0.0, 1.0, 2.0] {
            let row = u.floor() + dr;
            let off = 0.5 * row.rem_euclid(2.0);
            let col = (w - off).round_ties_even();
            for dc in [-1.0, 0.0, 1.0] {
                let (du, dv) = (u - row - 0.5, w - (col + dc + off));
                let d = du.abs() * 0.95 + dv.abs() + 0.25 * dv * dv;
                if d < best {
                    (second, lip, best) = (best, du, d);
                } else {
                    second = second.min(d);
                }
            }
        }
        let gap: f64 = ((second - best) / 0.4).clamp(0.0, 1.0);
        let scale = 0.2 * (0.55 - gap.powf(0.6)) - 0.2 * lip; // free edges towards the tail
        let plate = 0.24 * (0.5 - modulo(sv / 1.7, 1.0));
        let under = ((phi.abs() - 2.2) / 0.2).clamp(0.0, 1.0);
        let fade = ((x[1] - y0) / 1.5).clamp(0.0, 1.0) * ((x[2] - zlo) / 2.5).clamp(0.0, 1.0);
        // the rows pinch where the axis leaves the rump
        let fade = fade * ((vv - tt[j] * along).len() - 1.2).clamp(0.0, 1.0);
        (scale * (1.0 - under) + plate * under) * fade
    });
}
/// Head: local -Y forward. Returns its coordinates.
fn head(cfg: &Cfg, f: &mut Field, c: V3, mm: M3, s: f64) -> impl Fn(f64, f64, f64) -> V3 + use<> {
    let ll = move |x: f64, y: f64, z: f64| c + mm * v(x, y, z) * s;
    let ee = |x: f64, y: f64, z: f64, r: V3, rr: Option<M3>| Ellipsoid(ll(x, y, z), r * s, rr.map_or(mm, |rr| mm * rr));
    let jt = rot(26.0, 0.0, 0.0);
    let piv = v(0.0, -0.3, -0.6);
    let lj = |x: f64, y: f64, z: f64| {
        let q = piv + jt * (v(x, y, z) - piv);
        ll(q[0], q[1], q[2])
    };
    let mut ops = vec![
        add(ee(0.0, 0.3, 0.1, v(1.5, 1.6, 1.35), None), 0.5),
        add(ee(0.0, -0.6, 0.45, v(1.2, 0.9, 0.75), None), 0.8),
        add(ee(0.0, -1.5, -0.05, v(1.0, 1.2, 0.75), None), 0.8),
        add(Cuboid(ll(0.0, -2.3, 0.0), v(1.0, 0.65, 0.62) * s, 0.45 * s, mm), 0.7),
        sub(Ellipsoid(ll(0.0, -1.9, -0.85), v(0.85, 1.5, 0.34) * s, mm * rot(12.0, 0.0, 0.0)), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(sx * 1.05, -0.35, -0.45, v(0.7, 1.0, 0.8), None), 0.7));
    }
    // tongue
    ops.push(add(Ellipsoid(lj(0.0, -1.4, -1.0), v(0.85, 1.3, 0.4) * s, mm * jt), 0.5));
    ops.push(add(Ellipsoid(lj(0.0, -2.35, -0.95), v(0.7, 0.5, 0.42) * s, mm * jt), 0.4));
    ops.push(add(
        limb(&[lj(0.0, -0.6, -0.6), lj(0.0, -1.6, -0.55), lj(0.0, -2.5, -0.35)], &[0.42 * s, 0.4 * s, 0.26 * s], 5),
        0.15,
    ));
    f.apply_ops(&ops);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // nostrils lip bulging eye lids
        det.push(add(ee(sx * 0.48, -2.72, 0.38, v(0.42, 0.4, 0.36), None), 0.25));
        det.push(sub(ee(sx * 0.52, -3.05, 0.34, v(0.2, 0.24, 0.16), None), 0.1));
        det.push(add(
            limb(
                &[ll(sx * 0.4, -2.95, -0.32), ll(sx * 0.95, -2.5, -0.42), ll(sx * 1.05, -1.5, -0.55), ll(sx * 0.95, -0.7, -0.85)],
                &[0.2 * s, 0.22 * s, 0.2 * s, 0.16 * s],
                5,
            ),
            0.12,
        ));
        det.push(sub(ee(sx * 0.9, -1.25, 0.42, v(0.6, 0.62, 0.54), None), 0.15));
        det.push(add(ee(sx * 0.8, -1.15, 0.42, v(0.54, 0.54, 0.52), None), 0.05));
        det.push(add(Ring(ll(sx * 0.84, -1.22, 0.42), (mm * v(sx * 0.75, -0.62, 0.1)).unit(), 0.54 * s, 0.13 * s), 0.08));
        det.push(sub(Sphere(ll(sx * 1.16, -1.55, 0.44), 0.14 * s), 0.05));
        for [x, y, ln] in [[0.62, -2.6, 0.62], [0.8, -2.05, 0.26], [0.84, -1.6, 0.24], [0.22, -2.85, 0.2]] {
            // teeth
            det.push(add(
                limb(&[ll(sx * x, y, -0.35), ll(sx * x, y - 0.02, -0.42 - ln)], &[0.17 * s, cfg.r_feature(0.09 * s)], 3),
                0.05,
            ));
        }
        for (x, y, ln) in [(0.5, -2.4, 0.42), (0.68, -1.85, 0.12)] {
            det.push(add(limb(&[lj(sx * x, y, -0.8), lj(sx * x, y, -0.55 + ln)], &[0.16 * s, cfg.r_feature(0.09 * s)], 3), 0.05));
        }
        for j in 0..4 {
            // flaming brows
            let q = ll(sx * (0.5 + 0.27 * j as f64), -1.3 + 0.16 * j as f64, 1.0 - 0.04 * j as f64 * j as f64);
            det.push(add(
                lock(
                    cfg,
                    q,
                    mm * v(sx * (0.35 + 0.2 * j as f64), 0.55, 0.65 - 0.12 * j as f64),
                    mm * v(0.0, 0.5, 0.35),
                    2.0 + 0.45 * j as f64,
                    0.66,
                ),
                0.22,
            ));
        }
        let t = cfg.pick(0.95, 1.25); // ears: long, held out sideways
        let (b0, tip) = (ll(sx * 1.35, 0.35, 0.65), ll(sx * 2.75, 0.75, 0.75));
        let op = mm * v(sx * 0.25, -0.95, 0.25).unit();
        det.push(add(FlatCone::new(b0, tip, 0.95, 0.42, t, op.cross(tip - b0)).rounded(0.35), 0.35));
        det.push(sub(Ellipsoid(b0 * 0.55 + tip * 0.45 + op * (t * 0.5 + 0.12), v(0.5, 1.35, 0.42), basis(op, tip - b0)), 0.12));
    }
    for j in 0..7 {
        // beard
        let a = (j as f64 - 3.0) / 3.0;
        det.push(add(
            lock(
                cfg,
                lj(0.55 * a, -2.2 + 0.7 * a.abs(), -1.25),
                v(0.25 * a, -0.12, -1.0),
                v(0.2 * a, 0.9, -0.2),
                3.9 - 1.0 * a.abs(),
                0.62,
            ),
            0.2,
        ));
    }
    // one horn
    let h = vec![ll(0.0, -0.7, 0.95), ll(0.0, -1.25, 1.9), ll(0.0, -1.95, 2.9), ll(0.0, -2.5, 4.1), ll(0.0, -2.65, 5.5)];
    let qq = spline(&h, 9);
    let rs = linspace(0.0, 1.0, qq.len())
        .map(|t| interp(t, &[0.0, 0.3, 0.7, 1.0], &[1.45, 1.15, 0.8, cfg.pick(0.4, 0.58)]))
        .collect::<Vec<_>>();
    det.push(add(Tube::new(&qq, &rs, true), 0.5));
    det.push(add(Ellipsoid(h[0] + (h[1] - h[0]) * 0.1, v(2.0, 2.0, 1.2), basis(h[1] - h[0], v(0.0, 1.0, 0.1))), 0.6));
    f.apply_ops(&det);
    for i in (6..qq.len() - 6).step_by(2) {
        // growth rings
        f.add(Ring(qq[i], (qq[i + 1] - qq[i - 1]).unit(), rs[i] * 0.98, 0.17), 0.12);
    }
    ll
}

fn scene(cfg: &Cfg, hh: f64, r_top: f64, seed: u64) -> Result<Manifold> {
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.4), v(r_top, 1.0, hh + 9.0), cfg.vox(0.115));
    // strongbox, stove in from above
    let (c, mm) = (pp(-4.4, -13.0, 0.2), rot(0.0, 0.0, 16.0));
    let nz = Noise3::new(1.1, seed);
    let chest = move |p: V3| {
        let [u, vv, z] = mm.inv(p - c).0;
        let plank = 0.1 * (1.0 - (modulo(z / 1.45, 1.0) - 0.5).abs() / 0.08).clamp(0.0, 1.0)
            + (u * 3.0 + 2.0 * nz.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 2.0))).sin() * 0.03;
        let strap = ((0.55 - (u.abs() - 2.6).abs()) / 0.08).clamp(0.0, 1.0) * 0.17
            + 0.17 * ((0.4 - (z - 3.95).abs()) / 0.08).clamp(0.0, 1.0);
        let box_ = smax((u.abs() - 4.3).max(vv.abs() - 3.0), z - 4.4, 0.15) + plank - strap.clamp(0.0, 0.17);
        let dent = ((u - 0.3).powi(2) + (vv - 0.2).powi(2) + ((z - 4.7) * 1.15).powi(2)).sqrt() - 2.4 + 0.5 * nz.at(p);
        let burst = ((u - 1.0).hypot(z - 1.7) - 1.55 + 0.45 * nz.at(v(p[0] + 9.0, p[1], p[2]))).max(vv + 0.9);
        smax(smax(box_, -dent, 0.12), -burst, 0.12) * 0.75
    };
    g.add(Func(chest, c - v(5.6, 5.0, 0.6), c + v(5.6, 5.0, 5.0)), 0.0);
    for u in [-2.6, 2.6] {
        // rivets
        for z in [0.8, 2.2, 3.4] {
            g.add(Sphere(c + mm * v(u, -3.15, z), 0.26), 0.05);
        }
    }
    for j in 0..6 {
        // splinters round the hole
        let a = 2.0 * PI * j as f64 / 6.0 + 0.5;
        let q = c + mm * v(0.3 + 2.2 * a.cos(), 0.2 + 1.9 * a.sin(), 3.9);
        let d = mm * v(0.35 * a.cos(), 0.35 * a.sin(), 1.0);
        g.add(limb(&[q, q + d * rng.uniform(1.0, 1.9)], &[0.62, cfg.pick(0.36, 0.55)], 2), 0.08);
    }
    // money pouring out of the front
    let out = mm * v(0.15, -1.0, 0.0);
    let side = mm * v(1.0, 0.0, 0.0);
    let o = c + mm * v(1.0, -3.0, 0.0);
    g.add(Ellipsoid(o + out * 0.8 + v(0.0, 0.0, 0.1), v(2.6, 2.4, 1.3), mm), 0.3);
    for _ in 0..24 {
        let (r, b) = (rng.normal(0.0, 2.3).abs() + 0.2, rng.normal(0.0, 2.0));
        let q = o + out * r + side * b;
        let z = 0.42 + (1.25 * (1.0 - ((r - 0.8) / 2.4).powi(2) - (b / 2.6).powi(2))).max(0.0);
        if q[0].hypot(q[1]) > r_top - 1.8 {
            continue;
        }
        let lean = if z > 0.6 { 16.0 } else { 6.0 };
        g.add(
            coin(
                cfg,
                v(q[0], q[1], hh + z),
                rot(rng.uniform(-lean, lean), rng.uniform(-lean, lean), rng.uniform(0.0, 90.0)),
                1.1,
            ),
            0.02,
        );
    }
    for [x, y, a, z, s] in [
        [-0.6, -19.6, 25.0, 0.6, 1.0],
        [4.0, -17.6, -40.0, 0.6, 1.0],
        [-7.2, -19.0, 70.0, 0.6, 0.95],
        [-3.0, -17.4, -10.0, 1.75, 0.9],
        [1.8, -21.2, 5.0, 0.55, 0.9],
    ] {
        g.apply_ops(&ingot(pp(x, y, z), a, s));
    }
    // the official's cap, on its side: crown, raised back, long flat wings
    let (hc, hm) = (pp(11.2, -14.6, 1.75), rot(-16.0, 14.0, 32.0));
    let kk = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z);
    g.add(Ellipsoid(kk(0.0, 0.0, 0.0), v(2.2, 2.0, 1.6), hm), 0.0);
    g.add(Cuboid(kk(0.0, 1.15, 1.2), v(1.6, 0.95, 1.5), 0.6, hm), 0.35);
    g.add(Ring(kk(0.0, 0.0, -0.85), (hm * UP).unit(), 2.15, 0.42), 0.1);
    g.sub(Ellipsoid(kk(0.0, 0.0, -1.4), v(1.5, 1.3, 0.9), hm), 0.15);
    let wt = cfg.pick(0.36, 0.55);
    for sx in [-1.0, 1.0] {
        g.add(Cuboid(kk(sx * 4.0, 1.7, 0.75), v(2.4, 0.72, wt), 0.3, hm * rot(0.0, sx * 4.0, -sx * 5.0)), 0.12);
        g.add(Ellipsoid(kk(sx * 6.2, 1.9, 0.62), v(0.95, 0.95, wt * 1.05), hm), 0.2);
    }
    g.add(Ellipsoid(kk(0.0, -2.0, 0.2), v(0.6, 0.35, 0.6), hm), 0.06); // jade plaque
    // tied scroll
    let (a, b) = (pp(15.4, -7.8, 0.95), pp(19.8, -4.0, 0.95));
    let d = (b - a).unit();
    g.add(Tube::new(&[a, b], &[0.95, 0.95], false), 0.03);
    for t in [0.0, 1.0] {
        g.add(Tube::new(&[a + (b - a) * t - d * 0.7, a + (b - a) * t + d * 0.7], &[0.55, 0.55], false), 0.04);
        g.sub(Ring(a + (b - a) * t + d * (if t != 0.0 { 0.95 } else { -0.95 }), d.unit(), 0.6, 0.1), 0.02);
    }
    g.add(Ring((a + b) / 2.0, d.unit(), 0.95, 0.24), 0.05);
    if cfg.fdm {
        g.map(|_, d| d - 0.06);
    }
    g.map(|p, d| d.max((hh - 0.3 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.3))));
    g.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1719;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let g0 = 0.35; // sole height above the plate
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-10.0, -24.4, hh - 0.2), v(12.5, 21.5, hh + 34.0), cfg.vox(cfg.pick(0.145, 0.155)));
    // trunk
    let back = vec![
        pp(0.0, 11.4, 15.6),
        pp(0.0, 7.6, 16.8),
        pp(0.0, 2.4, 17.2),
        pp(0.0, -2.6, 18.6),
        pp(0.3, -7.2, 20.6),
        pp(0.9, -10.6, 20.6),
    ];
    let mut ops = vec![
        add(limb(&back, &[3.3, 3.5, 3.6, 4.0, 3.7, 3.0], 3), 0.0),
        add(Ellipsoid(pp(0.0, -2.4, 16.2), v(3.9, 5.6, 4.7), rot(-10.0, 0.0, 0.0)), 1.6),
        add(Ellipsoid(pp(0.1, -7.0, 17.0), v(3.4, 2.7, 4.0), M3::ID), 1.4),
        add(Ellipsoid(pp(0.0, 10.2, 15.4), v(3.7, 3.7, 3.7), M3::ID), 1.4),
    ];
    let mut hooves = Vec::new();
    let fr = [pp(-3.0, -5.6, 17.6), pp(-3.7, -4.6, 12.6), pp(-3.9, -10.4, 10.8), pp(-4.0, -12.4, 6.4)];
    let fl = [pp(3.0, -5.8, 18.0), pp(3.9, -5.6, 12.8), pp(4.9, -11.4, 12.4), pp(4.9, -11.2, 8.0)];
    for (jt, sx) in [(fr, -1.0), (fl, 1.0)] {
        let [sh, el, kn, ft] = jt;
        let vvv = (kn - el).unit();
        let up = vvv.cross(v(1.0, 0.0, 0.0)).unit();
        let up = if up[2] > 0.0 { up } else { -up };
        ops.push(add(Ellipsoid(pp(sx * 2.8, -4.0, 18.2), v(1.5, 2.8, 3.9), rot(-22.0, sx * 6.0, 0.0)), 1.0));
        ops.push(add(Ellipsoid((sh + el) / 2.0 + v(0.0, -0.4, 0.3), v(1.8, 2.3, 3.4), M3::ID), 0.8));
        ops.push(add(limb(&[sh, el], &[2.3, 1.6], 2), 0.8));
        ops.push(add(Sphere(el + v(0.0, 0.8, 0.0), 1.0), 0.6));
        ops.push(add(limb(&[el, el + (kn - el) * 0.4, kn], &[1.65, 1.6, 1.15], 3), 0.6));
        ops.push(add(Ellipsoid(el + vvv * 2.4 + up * 0.25, v(1.5, 1.5, 2.6), basis(vvv, up)), 0.5));
        ops.push(add(Sphere(kn, 1.32), 0.4));
        ops.push(add(limb(&[kn, (kn + ft) / 2.0, ft], &[1.1, 0.92, 1.1], 3), 0.4));
        ops.push(add(Sphere(ft, 1.18), 0.3));
    }
    hooves.push([v(-4.2, -13.4, hh + 3.6), v(0.0, -1.0, -0.18).unit(), v(0.0, -0.18, 1.0).unit(), fr[3]]);
    hooves.push([fl[3] + v(0.0, 1.5, -2.3), v(0.0, -0.45, -0.9).unit(), v(0.0, -0.9, 0.45).unit(), fl[3]]);
    for (sx, y) in [(-1.0, 7.6), (1.0, 12.4)] {
        let (hp, st, hk, ft) =
            (pp(sx * 2.6, 9.4, 15.6), pp(sx * 3.7, y - 3.6, 10.0), pp(sx * 3.5, y + 2.6, 6.8), pp(sx * 3.5, y + 0.9, g0 + 2.4));
        ops.push(add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.2, 0.8, 0.6), v(2.2, 3.7, 4.2), rot(26.0, 0.0, 0.0)), 1.0));
        ops.push(add(limb(&[hp, st], &[2.8, 1.9], 2), 0.8));
        ops.push(add(Sphere(st + v(0.0, -0.3, 0.0), 1.4), 0.6));
        ops.push(add(limb(&[st, st + (hk - st) * 0.35, hk], &[1.8, 1.65, 1.0], 3), 0.6));
        ops.push(add(limb(&[st + (hk - st) * 0.35 + v(0.0, 1.0, 0.7), hk + v(0.0, 0.8, 0.5)], &[0.8, 0.62], 2), 0.5));
        ops.push(add(Sphere(hk + v(0.0, 0.6, 0.1), 1.05), 0.4));
        ops.push(add(limb(&[hk, (hk + ft) / 2.0, ft], &[1.1, 0.95, 1.12], 3), 0.4));
        ops.push(add(Sphere(ft, 1.2), 0.3));
        hooves.push([pp(sx * 3.5, y - 0.1, g0), v(0.0, -1.0, 0.0), UP, ft]);
    }
    let mut det = Vec::new();
    for [c, d, u, ft] in hooves {
        let (b, dd) = hoof_ops(cfg, c, d, u, 2.35);
        ops.push(add(limb(&[ft, c + u * 2.0 - d * 0.4], &[1.15, 1.2], 2), 0.4));
        ops.extend(b);
        det.extend(dd);
    }
    f.apply_ops(&ops);
    // scales on the trunk
    let reversed = back.iter().rev().copied().collect::<Vec<_>>();
    // carried on past the rump, so the rows do not meet in a point on it
    let qq = spline(&[&reversed[..], &[pp(0.0, 16.5, 14.2)]].concat(), 14);
    let tt = gradient(&qq);
    let uuu = tt.iter().map(|&t| (UP - t * (t[2] / t.dot(t))).unit()).collect::<Vec<_>>();
    scales(&mut f, &qq, &uuu, -3.5, 12.0);
    f.apply_ops(&det);
    // flame tufts at the joints
    for (q, sx) in [
        (fr[1] + v(0.0, 1.3, 0.0), -1.0),
        (fl[1] + v(0.0, 1.3, 0.0), 1.0),
        (pp(-3.5, 11.2, 7.4), -1.0),
        (pp(3.5, 16.0, 7.4), 1.0),
    ] {
        for j in 0..4 {
            f.add(
                lock(
                    cfg,
                    q + v(sx * 0.35 * (j % 2) as f64, 0.0, 1.1 - 0.75 * j as f64),
                    v(sx * 0.25, 1.0, 0.45 - 0.35 * j as f64),
                    v(0.0, 0.2, 0.9),
                    2.7 - 0.25 * j as f64,
                    0.68,
                ),
                0.22,
            );
        }
    }
    // tail
    let rt = pp(0.0, 13.6, 17.0);
    f.add(limb(&[rt - v(0.0, 1.5, 0.4), rt, rt + v(0.0, 1.8, 1.6), rt + v(0.4, 1.9, 4.0)], &[1.7, 1.4, 1.3, 1.4], 5), 0.7);
    for j in 0..12 {
        let a = 2.4 * j as f64;
        let b = rt + v(0.3 + 0.7 * a.cos(), 1.7 + 0.6 * a.sin(), 2.0 + 0.32 * j as f64);
        let d = v(0.55 * a.cos(), 0.35 + 0.45 * a.sin(), 1.0);
        f.add(lock(cfg, b, d, v(0.5 * a.cos(), -1.5, 0.9), 4.8 + 0.12 * j as f64, 0.95), 0.2);
    }
    // head and mane
    let s = 2.1;
    let hc = pp(1.7, -12.6, 20.8);
    let mm = rot(27.0, 0.0, 24.0);
    f.add(Ellipsoid((hc + pp(0.6, -8.6, 20.6)) / 2.0 + v(0.0, 0.6, 0.0), v(3.5, 3.6, 3.7), M3::ID), 1.4);
    let (ax0, ax1) = (hc + mm * v(0.0, 0.9, 0.0) * s, pp(0.1, -4.6, 19.2));
    let (mut curls, mut trail) = (Vec::new(), Vec::new());
    for (i, q) in linspace(0.0, 1.0, 5).enumerate() {
        let o = ax0 + (ax1 - ax0) * q;
        let ax = (ax1 - ax0 + v(0.0, 0.0, -1.2 * q)).unit();
        let (uu, vv, _) = frame(ax, UP);
        let n = [11, 11, 12, 14, 14][i];
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64;
            let d = uu * a.cos() + vv * a.sin();
            let Some(p) = f.surface_point(o, d, 8.0) else { continue };
            if i < 4 {
                curls.push(curl(p, d - ax * 0.15, ax, 1.42 * rng.uniform(0.92, 1.08), if d[0] > 0.0 { 1.0 } else { -1.0 }));
            } else {
                trail.push(lock(
                    cfg,
                    p - d * 0.2,
                    ax + d * 0.35 + v(0.0, 0.0, -0.35),
                    d * 0.3 + v(0.0, 0.3, 0.5),
                    3.9 * rng.uniform(0.85, 1.15),
                    0.95,
                ));
            }
        }
    }
    for p in trail.into_iter().chain(curls.into_iter().rev()) {
        f.add(p, 0.12);
    }
    let ll = head(cfg, &mut f, hc, mm, s);
    for x in [-0.8_f64, -0.4, 0.0, 0.4, 0.8] {
        // forelock, swept back over the crown
        f.add(
            lock(
                cfg,
                ll(x, -0.1 + 0.25 * x.abs(), 1.2 - 0.25 * x.abs()),
                mm * v(0.35 * x, 1.0, 0.45),
                v(0.0, 0.5, -0.5),
                4.2 - x.abs(),
                0.95,
            ),
            0.18,
        );
    }
    // crest of flame tufts down the back
    for i in (36..qq.len() - 15).step_by(4) {
        if let Some(tp) = f.surface_point(qq[i], uuu[i], 6.0) {
            let t = tt[i].unit();
            for sx in [-1.0, 1.0] {
                f.add(
                    lock(cfg, tp + v(sx * 0.4, 0.0, -0.35), uuu[i] * 0.55 + t + v(sx * 0.3, 0.0, 0.0), uuu[i] * 0.7, 2.3, 0.62),
                    0.16,
                );
            }
            f.add(lock(cfg, tp - uuu[i] * 0.3, uuu[i] * 0.9 + t * 0.8, uuu[i] * 0.5 + t * 0.5, 2.9, 0.72), 0.16);
        }
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.06);
    }
    f.floor(hh - 0.1);
    let tp = f.surface_point(pp(0.0, -2.6, 18.6), UP, 8.0).ok_or("no skin where tp belongs")?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let m = base.union(&scene(cfg, hh, r_top, seed)?).union(&f.to_solid()?);
    let m = largest(m);
    figure(m, &[("top", tp[2] - hh)])
}
