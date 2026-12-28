//! Flower Seller (#1730), Medium NPC, 25 mm base: she steps forward from the fountain and holds out a single rose. There is
//! a gap in her tray where it was. The duck on the curb behind her has helped itself to a tulip.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::common::arange;
use crate::kits::folk::*;
use crate::kits::foliage::Leaf;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
const S: f64 = 0.93;
/// Axis of her skirt.
const SELF: (f64, f64) = (1.9, -0.2);
/// Middle of the fountain (outside the base) and middle radius of its curb.
const POOL: (f64, f64) = (-6.5, 8.8);
const CURB: f64 = 6.0;
/// Middle of the tray and its half size.
const TRAY: V3 = v(1.9, -4.7, 14.9 + H);
const TRAY_E: V3 = v(4.2, 2.5, 0.75);
const BUCKET: (f64, f64) = (8.2, 3.4);
/// Direction of the rose's stem.
const STEM: V3 = v(-0.12, -0.35, 1.0);

fn joints() -> Joints {
    let mut p = Pose {
        scale: S,
        pelvis: at(SELF.0, SELF.1 + 0.15, 14.7),
        pelvis_rot: v(0.0, 0.0, 3.0),
        chest_rot: v(4.0, 0.0, -5.0),
        head_rot: v(-4.0, 5.0, -7.0),
        head_scale: 1.12,
        span_mul: 0.86,
        hand: Sides(at(-3.6, -7.3, 21.8), at(7.1, -4.7, 15.2)),
        elbow_pole: Sides(v(-0.8, 0.1, -1.0), v(1.0, 0.8, -0.2)),
        ..Pose::default()
    };
    p.pelvis[2] += H + 28.2 - p.solve().crown[2];
    p.solve()
}

/// The dress: a fitted bodice and a full skirt that swings back as she steps.
fn dress(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let (n, m) = cfg.choose((9.0, 14.0), (7.0, 11.0));
    let deep = cfg.pick(1.0, 0.85);
    Gown {
        rows: vec![
            [-0.3, 5.0, 4.7, 0.0, 0.2],
            [0.6, 4.9, 4.6, 0.0, 0.2],
            [4.0, 4.4, 4.0, 0.0, 0.1],
            [9.0, 3.8, 3.2, 0.0, 0.05],
            [12.6, 3.4, 2.65, 0.0, 0.05],
            [14.6, 2.95, 2.3, 0.0, 0.05],
            [17.2, 2.05, 1.7, 0.0, 0.0],
            [19.0, 2.4, 1.9, 0.0, -0.1],
            [20.6, 2.65, 1.95, 0.0, -0.2],
            [21.7, 2.6, 1.75, 0.0, -0.25],
        ],
        folds: move |a: f64, z: f64| {
            let amp = interp(z, &[(0.0, 0.42), (3.0, 0.36), (9.0, 0.22), (14.0, 0.1), (16.5, 0.05), (18.0, 0.0)]);
            deep * amp * ((n * a + 0.12 * z).sin() + 0.4 * (m * a - 0.15 * z + 1.1).sin())
        },
        frame: Local(at(SELF.0, SELF.1, 0.0), M3::ID, 1.0),
    }
}

/// Cloth of the shawl, before its edge is cut.
fn shawl(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync> {
    let deep = cfg.pick(0.1, 0.08);
    Gown {
        rows: vec![
            [12.0, 3.75, 3.05, 0.0, 0.15],
            [15.0, 3.2, 2.65, 0.0, 0.1],
            [17.4, 2.95, 2.4, 0.0, 0.0],
            [19.2, 3.85, 2.45, 0.0, -0.05],
            [20.8, 4.3, 2.4, 0.0, -0.1],
            [22.0, 4.0, 2.1, 0.0, -0.1],
            [22.7, 2.9, 1.8, 0.0, -0.1],
            [23.2, 1.8, 1.45, 0.0, -0.1],
        ],
        // creases that run from the shoulders to the knot
        folds: move |a: f64, z: f64| deep * smoothstep(23.0, 21.5, z) * (2.6 * z + 5.0 * a.abs()).sin(),
        frame: Local(at(SELF.0, SELF.1, 0.0), M3::ID, 1.0),
    }
}

/// Height of the shawl's edge at an angle in degrees: high in front, a point down the back.
fn shawl_edge(deg: f64) -> f64 {
    interp(deg.abs(), &[(0.0, 18.9), (25.0, 18.8), (60.0, 18.6), (110.0, 18.2), (145.0, 15.8), (180.0, 12.9)])
}

/// Angle round her axis, 0 in front, positive toward her left (radians).
fn angle(p: V3) -> f64 {
    (p[0] - SELF.0).atan2(SELF.1 - p[1])
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let cloth = shawl(cfg);
    let (lo, hi) = cloth.bbox();
    let cut = move |p: V3| smax(cloth.at(p), (shawl_edge(angle(p).to_degrees()) - (p[2] - H)) * 0.55, 0.15);
    o.push(add(Func(cut, lo, hi), 0.0));
    // open at the throat
    o.push(sub(Ellipsoid(at(SELF.0, SELF.1 - 2.2, 22.9), v(0.95, 1.3, 1.5), M3::ID), 0.25));
    o.push(add(dress(cfg), 0.1));
    for sx in [-1.0, 1.0] {
        o.push(add(Ellipsoid(at(SELF.0 + sx * 0.95, SELF.1 - 1.35, 19.9), v(1.05, 0.8, 1.0), M3::ID), 0.7));
    }
    // the knee of the leading leg pushes the skirt forward
    o.push(add(Ellipsoid(at(3.2, -2.5, 8.0), v(1.7, 1.5, 3.8), M3::ID), 1.2));
    // apron
    let under = dress(cfg);
    let (lo, hi) = under.bbox();
    let t = cfg.pick(0.32, 0.5);
    let apron = move |p: V3| {
        let (z, a) = (p[2] - H, angle(p).abs());
        let side = (a - interp(z, &[(3.0, 0.78), (12.0, 0.72), (17.0, 0.5)])) * 2.6;
        smax(smax(under.at(p) - t, side, 0.12), (z - 17.0).max(3.4 - z), 0.12)
    };
    let pad = V3::splat(0.6);
    o.push(add(Func(apron, lo - pad, hi + pad), 0.05));
    o
}

/// Neck, arms, hands and the shoe that comes out under the hem.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x, y, z) * S);
    let mut o = vec![
        add(Ellipsoid(c(0.0, 0.1, 0.3), v(2.4, 1.6, 2.6) * S, j.rc), 0.2),
        add(Cone(c(0.0, 0.35, 2.2), j.neck + j.rh * v(0.0, 0.1, 1.2), 1.0 * S, 0.84 * S), 0.5),
    ];
    for sx in [-1.0, 1.0] {
        o.extend(bandit::arm_ops(j, sx, 0.92, false));
        let (a, b) = (j.elbow[sx], j.wrist[sx]);
        // turned-back cuff
        let d = (b - a).unit();
        o.push(add(Cone(mix(a, b, 0.7), mix(a, b, 0.88), 0.72, 0.8), 0.1));
        o.push(add(hoop(mix(a, b, 0.88), d, 0.66, cfg.pick(0.3, 0.42)), 0.05));
    }
    // right hand on the stem: the back of the hand outward, the thumb up
    let r = cfg.r_haft(0.34);
    let (h, out) = (j.hand[-1.0], v(-1.0, 0.0, -0.1));
    o.extend(grip(cfg, h, -STEM, out, r, 0.86, -1.0));
    o.push(add(Cone(j.wrist[-1.0], h + out.unit() * (r + 0.35), 0.5, 0.48), 0.22));
    // left hand on the bar at the end of the tray, the thumb in front
    let (h, out) = (j.hand[1.0], v(1.0, 0.0, 0.15));
    o.extend(grip(cfg, h, v(0.0, -1.0, 0.0), out, cfg.r_haft(0.36), 0.88, 1.0));
    o.push(add(Cone(j.wrist[1.0], h + out.unit() * 0.75, 0.5, 0.5), 0.22));
    o.extend(shoe(at(3.3, -3.8, 1.5), v(0.12, -1.0, 0.0), S));
    o
}

/// Young woman's face, hair and straw bonnet.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 0.2], [1.78, 2.12, 2.1]), 0.2),
        add(l.ell([0.0, -0.72, -0.75], [1.45, 1.35, 1.55]), 0.6),
        add(l.sphere([0.0, -1.56, -1.95], 0.42), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.92, -1.48, -0.8], 0.55), 0.35)); // cheeks lifted by the smile
        o.push(sub(l.ell([s * 0.68, -2.2, 0.04], [0.5, 0.36, 0.36]), 0.2));
        o.push(add(l.ell([s * 0.68, -1.74, 0.03], [0.43, 0.32, 0.37]), 0.04));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.68 - 0.04, -2.1, 0.02], 0.16), 0.02));
            for (h, r) in [(0.36, 0.13), (-0.32, 0.09)] {
                let lid: Vec<[f64; 3]> = linspace(-80.0, 80.0, 7)
                    .map(|a: f64| {
                        let (n, c) = a.to_radians().sin_cos();
                        [s * (0.68 + 0.46 * n), -2.0 + 0.2 * n.abs(), 0.03 + h * c]
                    })
                    .collect();
                o.push(add(l.tube(&lid, &[r]), 0.03));
            }
            let brow: Vec<[f64; 3]> =
                linspace(0.25, 1.2, 6).map(|x: f64| [s * x, -2.0 + 0.27 * x * x, 0.58 + 0.2 * (PI * x / 1.3).sin()]).collect();
            o.push(add(l.tube(&brow, &[0.1, 0.12, 0.08]), 0.08));
        }
        o.push(add(l.sphere([s * 0.19, -2.17, -0.66], 0.18), 0.1));
        // hair parted in the middle, drawn over the temples
        let wave = [[0.0, -1.5, 1.72], [s * 0.85, -1.62, 1.35], [s * 1.5, -1.2, 0.55], [s * 1.72, -0.6, -0.5], [s * 1.55, 0.3, -1.4]];
        o.push(add(l.tube(&wave, &[cfg.pick(0.34, 0.45), 0.46, 0.5, 0.45]), 0.15));
        if !cfg.fdm {
            let comb = wave.map(|p| [p[0] * 1.12, p[1] - 0.36, p[2] + 0.18]);
            o.push(sub(l.tube(&comb, &[0.1]), 0.04));
        }
    }
    o.push(add(l.cone([0.0, -1.88, 0.3], [0.0, -2.34, -0.54], 0.18, 0.2), 0.16));
    o.push(add(l.sphere([0.0, -2.36, -0.56], 0.24), 0.1));
    o.push(add(l.ell([0.0, -1.87, -1.2], [0.5, 0.24, 0.14]), 0.08));
    o.push(add(l.ell([0.0, -1.84, -1.48], [0.42, 0.26, 0.17]), 0.08));
    let w = cfg.pick(0.08, 0.13);
    o.push(sub(l.tube(&[[-0.66, -1.84, -1.14], [-0.35, -2.05, -1.33], [0.0, -2.13, -1.37], [0.35, -2.05, -1.33], [0.66, -1.84, -1.14]], &[w]), 0.03));
    o.push(add(l.ell([0.0, 0.8, 0.0], [1.95, 1.75, 2.0]), 0.2));
    o.extend(bonnet(cfg, &l));
    o
}

/// Straw bonnet: a crown sewn from coils of plaited straw, the brim open round the face.
fn bonnet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    // t runs from the back of the head to the edge of the brim, (x, w) across it
    let ax = v(0.0, -1.0, 0.12).unit();
    let up = v(0.0, 0.12, 1.0).unit();
    let mid = v(0.0, 0.1, 0.35);
    let radius = |t: f64| 2.45 + 0.24 * t.max(0.0) + 0.055 * t.max(0.0).powi(2);
    let (front, low) = (2.6, -1.5);
    let half = cfg.pick(0.27, 0.42) / l.s;
    let ridge = cfg.pick(0.055, 0.0);
    let k = *l;
    let straw = move |p: V3| {
        let q = k.r.inv(p - k.c) / k.s - mid;
        let (t, w) = (q.dot(ax), q.dot(up));
        let r = q[0].hypot(w);
        // the brim is a flaring shell, the crown a solid dome behind it
        let brim = smax((r - radius(t)).abs() - half, (t - front).max(-0.3 - t), 0.1);
        let crown = smax(q.len() - 2.5, t - 0.1, 0.1);
        let run = if t > 0.0 { t } else { -2.5 * (-t).atan2(r) };
        let weave = ridge * (TAU * run / 0.52).cos();
        smax((brim.min(crown) + weave) * 0.85, low - w, 0.12) * k.s
    };
    let c = l.p(0.0, -0.3, 0.4);
    let e = V3::splat(4.6 * l.s);
    let mut o = vec![add(Func(straw, c - e, c + e), 0.05)];
    let rim = |deg: f64, t: f64, out: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        let q = mid + ax * t + (v(1.0, 0.0, 0.0) * s + up * c) * (radius(t) + out);
        l.p(q[0], q[1], q[2])
    };
    // rolled edge, and the ribbon round the crown
    let line = |a: f64, t: f64, out: f64| linspace(-a, a, 25).map(|d| rim(d, t, out)).collect::<Vec<_>>();
    o.push(add(Tube::new(&line(113.0, front, 0.0), &[cfg.pick(0.36, 0.48); 25], true), 0.06));
    for t in cfg.choose(vec![-0.1, 0.28], vec![0.1]) {
        o.push(add(Tube::new(&line(122.0, t, 0.14), &[cfg.pick(0.3, 0.45); 25], true), 0.05));
    }
    // tied under the chin, the bow a little to her left
    let r = cfg.pick(0.32, 0.46);
    for s in [-1.0, 1.0] {
        let a = rim(s * 118.0, 0.1, -0.05);
        o.push(add(curve(&[a, l.p(s * 1.75, -0.7, -1.75), l.p(s * 0.95, -1.3, -2.35), l.p(0.3, -1.7, -2.6)], &[r]), 0.08));
        let knot = l.p(0.3, -1.8, -2.62);
        let ring = l.p(0.3 + s * 0.72, -1.95, -2.55);
        o.push(add(hoop(ring, l.dir(0.0, -1.0, 0.15), 0.46, cfg.pick(0.27, 0.4)), 0.08));
        o.push(add(curve(&[knot, l.p(0.3 + s * 0.35, -1.95, -3.1), l.p(0.3 + s * 0.5, -1.9, -3.75)], &[r, r, r]), 0.1));
    }
    o.push(add(l.sphere([0.3, -1.88, -2.62], cfg.pick(0.42, 0.52)), 0.06));
    // flowers in the ribbon
    for (d, t, r) in [(42.0, 0.35, 0.95), (68.0, 0.1, 0.8), (20.0, 0.1, 0.72)] {
        let c = rim(d, t, 0.35);
        let n = (rim(d, t, 1.0) - rim(d, t, 0.0)).unit();
        o.push(add(Cone(c - n * 0.5, c + n * 0.1, 0.5 * r, 0.6 * r), 0.1));
        daisy(cfg, &mut o, c, n, r);
    }
    o
}

/// Plait over her left shoulder: strands that cross, a ribbon and a loose end.
fn plait(cfg: &Cfg, l: &Local, cloth: &Gown<impl Fn(f64, f64) -> f64 + Send + Sync>) -> Vec<Op> {
    let p = spline(&[l.p(1.35, 0.3, -1.3), cloth.on(66.0, 21.9, 0.3).0, cloth.on(56.0, 20.3, 0.4).0, cloth.on(50.0, 18.7, 0.45).0, cloth.on(47.0, 17.4, 0.75).0], 4);
    let n = p.len();
    let mut o = vec![add(curve(&p, &[0.5, 0.45, 0.35]), 0.1)];
    for i in 1..n - 2 {
        let d = (p[i + 1] - p[i - 1]).unit();
        let (_, out) = cloth.on(56.0, 20.0, 0.0);
        let side = d.cross(out).unit() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let s = 1.0 - 0.3 * i as f64 / n as f64;
        o.push(add(Ellipsoid(p[i] + side * (0.3 * s) + out * 0.12, v(0.46, 0.46, 0.74) * s, basis(d - side * 0.75, out)), 0.05));
    }
    let (a, b) = (p[n - 2], p[n - 1]);
    o.push(add(hoop(a, b - a, 0.38, cfg.pick(0.27, 0.4)), 0.05));
    o.push(add(curve(&[a, b, b - UP * 0.7], &[0.4, 0.52, cfg.pick(0.3, 0.5)]), 0.08));
    o
}

/// Rose in bloom: petals laid round a heart that is still rolled up.
fn rose(cfg: &Cfg, o: &mut Vec<Op>, c: V3, up: V3, r: f64) {
    let up = up.unit();
    let m = basis(up, v(0.2, -1.0, 0.1));
    let dir = |a: f64| m.0[0] * a.cos() + m.0[1] * a.sin();
    o.push(add(Ellipsoid(c, v(0.74, 0.74, 0.85) * r, m), 0.05));
    let t = cfg.pick(0.25 * r, 0.32 * r).max(cfg.pick(0.24, 0.34));
    for (n, a0, off, lift, tilt) in [(5, 0.3, 0.6, -0.12, 0.45), (3, 0.9, 0.38, 0.14, 0.2)] {
        for a in round(n, a0) {
            let d = dir(a);
            o.push(add(Ellipsoid(c + d * (off * r) + up * (lift * r), v(0.62 * r, t, 0.78 * r), basis(up + d * tilt, d)), 0.04));
        }
    }
    if !cfg.fdm {
        // the roll of the heart
        let p: Vec<V3> = linspace(0.0, 1.0, 22)
            .map(|t| {
                let q = (0.08 + 0.42 * t) * r;
                c + dir(t * 2.1 * TAU) * q + up * (0.87 * r * (1.0 - (q / (0.78 * r)).powi(2)).sqrt())
            })
            .collect();
        o.push(sub(Tube::new(&p, &[0.1; 22], true), 0.03));
    }
}

/// Daisy: a ring of petals round a button.
fn daisy(cfg: &Cfg, o: &mut Vec<Op>, c: V3, up: V3, r: f64) {
    let up = up.unit();
    let m = basis(up, v(0.2, -1.0, 0.1));
    let n = cfg.choose(8, 5);
    for a in round(n, 0.2) {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        let e = v(cfg.pick(0.34, 0.55) * r, cfg.pick(0.27, 0.4), 0.55 * r);
        o.push(add(Ellipsoid(c + d * (0.62 * r) + up * 0.08, e, basis(d + up * 0.25, up)), 0.04));
    }
    o.push(add(Ellipsoid(c + up * 0.15, v(0.42 * r, 0.42 * r, 0.4 * r).max(V3::splat(cfg.pick(0.3, 0.42))), m), 0.04));
}

/// Tulip: a closed cup of petals with three points.
fn tulip(cfg: &Cfg, o: &mut Vec<Op>, c: V3, up: V3, r: f64) {
    let up = up.unit();
    let m = basis(up, v(0.2, -1.0, 0.1));
    let dir = |a: f64| m.0[0] * a.cos() + m.0[1] * a.sin();
    o.push(add(Ellipsoid(c, v(0.8, 0.8, 1.05) * r, m), 0.08));
    for a in round(3, 0.4) {
        let (d, e) = (dir(a), dir(a + PI / 3.0));
        o.push(add(Cone(c + d * (0.42 * r) + up * (0.3 * r), c + d * (0.42 * r) + up * (1.3 * r), 0.44 * r, cfg.pick(0.25, 0.42)), 0.08));
        if !cfg.fdm {
            o.push(sub(curve(&[c + e * (0.62 * r) - up * (0.7 * r), c + e * (0.84 * r), c + e * (0.55 * r) + up * r], &[0.11]), 0.04));
        }
    }
}

/// The rose she holds out.
fn offered(cfg: &Cfg, h: V3) -> Vec<Op> {
    let a = STEM.unit();
    let r = cfg.r_haft(0.34);
    let top = h + a * 4.4;
    let mut o = vec![add(curve(&[h - a * 2.4 + v(0.1, 0.15, 0.0), h - a * 0.6, h + a * 0.8, h + a * 2.6 + v(-0.1, 0.1, 0.0), top], &[r]), 0.0)];
    o.push(add(Cone(top - a * 1.25, top - a * 0.6, r, 0.62), 0.12));
    rose(cfg, &mut o, top, a, 1.35);
    // sepals and leaves
    let t = cfg.pick(0.3, 0.45);
    let m = basis(a, v(0.0, -1.0, 0.0));
    for b in round(cfg.choose(5, 4), 0.0) {
        let d = m.0[0] * b.cos() + m.0[1] * b.sin();
        o.push(add(Leaf::new(top - a * 1.15, d + a * 0.45, a, 1.35, 0.42, t, 0.35), 0.08));
    }
    for (k, d) in [(1.7, v(-0.9, -0.3, 0.35)), (2.25, v(0.9, 0.1, 0.4))] {
        o.push(add(Leaf::new(h + a * k, d, a, 1.9, 0.68, t, 0.35), 0.12));
    }
    o
}

/// The tray with its flowers. Added before the dress, whose front it touches.
fn tray(cfg: &Cfg) -> Vec<Op> {
    let e = TRAY_E;
    let wall = cfg.pick(0.32, 0.5);
    let mut o = vec![
        add(Cuboid(TRAY, e, 0.18, M3::ID), 0.0),
        sub(Cuboid(TRAY + UP * 0.6, v(e[0] - wall * 1.6, e[1] - wall * 1.6, 0.75), 0.1, M3::ID), 0.03),
    ];
    if !cfg.fdm {
        // joint between two boards round the outside, nails at the corners
        for y in [-1.0, 1.0] {
            o.push(sub(rod(TRAY + v(-e[0], y * e[1], -0.05), TRAY + v(e[0], y * e[1], -0.05), 0.09), 0.03));
            for x in [-1.0, 1.0] {
                for z in [-0.4, 0.35] {
                    o.push(add(Sphere(TRAY + v(x * (e[0] - 0.4), y * (e[1] - 0.02), z), 0.17), 0.03));
                }
            }
        }
    }
    // bar at her left end, where she holds it
    let r = cfg.r_haft(0.36);
    let bar = |y: f64| TRAY + v(5.2, y, 0.3);
    o.push(add(rod(bar(-1.7), bar(1.7), r), 0.0));
    for y in [-1.7, 1.7] {
        o.push(add(rod(bar(y) - v(1.4, 0.0, 0.0), bar(y), r), 0.1));
    }
    // greenery, then the flowers in three rows
    o.push(add(Ellipsoid(TRAY + UP * 0.1, v(e[0] - 0.35, e[1] - 0.3, 0.95), M3::ID), 0.15));
    let top = TRAY + UP * 0.95;
    let t = cfg.pick(0.3, 0.45);
    for (i, x) in linspace(-3.2, 3.2, 5).enumerate() {
        for (k, y) in [-1.55, 0.0, 1.55].into_iter().enumerate() {
            let q = v(x + 0.25 * (k as f64 - 1.0), y, -0.05 - 0.012 * x * x);
            let up = v(0.07 * x, 0.2 * y - 0.12, 1.0).unit();
            let c = top + q;
            if (i, k) == (1, 0) {
                // the gap: this one is in her hand
                for d in [v(-0.8, -0.3, 0.25), v(0.7, -0.5, 0.3), v(0.1, 0.8, 0.35)] {
                    o.push(add(Leaf::new(c - UP * 0.35, d, UP, 1.25, 0.5, t, 0.2), 0.1));
                }
                continue;
            }
            o.push(add(Cone(c - up * 0.6, c + up * 0.3, 0.5, 0.5), 0.12));
            match (i + 2 * k) % 3 {
                0 => rose(cfg, &mut o, c + up * 0.55, up, 0.92),
                1 => daisy(cfg, &mut o, c + up * 0.5, up, 1.0),
                _ => tulip(cfg, &mut o, c + up * 0.7, up, 0.78),
            }
        }
    }
    // leaves that hang over the edge
    for (x, y, d) in [
        (-2.4, -2.1, v(-0.3, -1.0, 0.25)),
        (0.7, -2.1, v(0.2, -1.0, 0.2)),
        (3.0, -2.1, v(0.4, -1.0, 0.25)),
        (-3.8, 0.7, v(-1.0, 0.2, 0.25)),
        (-3.8, -0.9, v(-1.0, -0.3, 0.2)),
    ] {
        o.push(add(Leaf::new(TRAY + v(x, y, 0.6), d, UP, 1.7, 0.62, t, 0.5), 0.12));
    }
    o
}

/// Fountain curb and the water behind it, cut off by the edge of the base.
fn fountain(cfg: &Cfg) -> Vec<Op> {
    let r_top = base_dims(DIAM).2;
    let joint = cfg.pick(0.1, 0.16);
    let f = move |p: V3| {
        let (x, y, z) = (p[0] - POOL.0, p[1] - POOL.1, p[2] - H);
        let d = x.hypot(y);
        // rings run over the water from where the jet falls, off the base
        let water = smax(d - CURB, z - 1.75 - 0.16 * (d * TAU / 1.5).cos(), 0.1) * 0.8;
        let wall = smax((d - CURB).abs() - 0.92, z - 2.6, 0.15);
        let lip = smax((d - CURB).abs() - 1.15, (z - 2.65).abs() - 0.38, 0.25);
        // joints between the stones
        let step = 24.0_f64.to_radians();
        let a = y.atan2(x) + 0.2;
        let gap = (a - (a / step).round() * step).abs() * d;
        let stone = smax(wall.min(lip), joint * 1.6 - gap, 0.12);
        let core = smax((d - CURB).abs() - 0.92 + joint * 1.5, z - 2.9 + joint, 0.1);
        smax(water.min(stone).min(core), p[0].hypot(p[1]) - r_top + 0.1, 0.1)
    };
    let e = CURB + 1.4;
    let mut o = vec![add(Func(f, at(POOL.0 - e, POOL.1 - e, -0.8), at(POOL.0 + e, POOL.1 + e, 3.3)), 0.05)];
    o.push(add(Ellipsoid(at(-6.4, 6.5, 1.85), v(0.75, 0.5, cfg.pick(0.3, 0.4)), rot(0.0, 8.0, 30.0)), 0.06));
    o
}

/// Bucket of tulips.
fn bucket(cfg: &Cfg) -> Vec<Op> {
    let c = |z: f64| at(BUCKET.0, BUCKET.1, z);
    let h = 4.2;
    let rad = |z: f64| 1.7 + 0.1 * z;
    let mut o = vec![add(sculpt::disc(c(-0.3), c(h), rad(0.0), rad(h), 0.12), 0.05)];
    if !cfg.fdm {
        for a in round(12, 0.1) {
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(sub(rod(c(0.5) + d * rad(0.5), c(h) + d * rad(h), 0.09), 0.03));
        }
    }
    for z in [1.0, 3.2] {
        o.push(add(hoop(c(z), UP, rad(z), cfg.pick(0.26, 0.4)), 0.04));
    }
    let wall = cfg.pick(0.4, 0.55);
    o.push(sub(sculpt::disc(c(h - 0.7), c(h + 1.0), rad(h) - wall - 0.05, rad(h) - wall + 0.1, 0.1), 0.04));
    let t = cfg.pick(0.32, 0.46);
    for (a, out, z, r) in [
        (-100.0_f64, 1.5, 8.3, 1.05),
        (-35.0, 1.55, 9.6, 1.1),
        (30.0, 1.5, 8.0, 1.0),
        (95.0, 1.6, 9.3, 1.1),
        (165.0, 1.35, 8.7, 1.0),
        (0.0, 0.0, 10.9, 1.1),
    ] {
        let (s, co) = a.to_radians().sin_cos();
        let d = v(co, s, 0.0);
        let (foot, tip) = (c(h - 0.9) + d * (0.6 * out), c(z) + d * out);
        let k = cfg.r_haft(0.36);
        o.push(add(curve(&[foot, mix(foot, tip, 0.55) - d * 0.1, tip], &[k * 1.15, k, k]), 0.1));
        tulip(cfg, &mut o, tip + UP * 0.6, UP + d * 0.25, r);
        o.push(add(Leaf::new(foot, d * 0.55 + UP + v(-s, co, 0.0) * 0.35, d * -1.0, 3.7, 0.62, t, -0.5), 0.12));
    }
    o
}

/// The duck on the curb, a tulip crosswise in its bill.
fn duck(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.5, 2.95, 2.95), rot(0.0, 0.0, 32.0), 0.96);
    let mut o = vec![
        add(l.ell_r([0.0, 0.2, 0.95], [1.15, 1.8, 1.05], rot(-8.0, 0.0, 0.0)), 0.1),
        add(l.cone([0.0, 1.35, 1.35], [0.0, 2.35, 2.05], 0.62, cfg.pick(0.3, 0.45)), 0.3),
        add(l.tube(&[[0.0, -0.95, 1.3], [0.0, -1.35, 2.3], [0.0, -1.3, 3.2]], &[0.85, 0.6, 0.6]), 0.3),
        add(l.ell([0.0, -1.5, 3.5], [0.74, 0.88, 0.74]), 0.15),
        add(l.ell_r([0.0, -2.4, 3.32], [0.44, 0.72, cfg.pick(0.27, 0.42)], rot(6.0, 0.0, 0.0)), 0.12),
        // ring round the neck
        add(hoop(l.p(0.0, -1.36, 2.35), l.dir(0.0, 0.1, 1.0), 0.56, cfg.pick(0.24, 0.4)), 0.05),
        // curled feather on the tail
        add(l.tube(&[[0.0, 1.5, 1.9], [0.0, 1.95, 2.55], [0.0, 1.45, 2.8]], &[cfg.pick(0.3, 0.45)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.92, 0.5, 1.25], [0.38, 1.4, 0.75], rot(-10.0, 0.0, -s * 8.0)), 0.06));
        if cfg.fdm {
            o.push(add(l.sphere([s * 0.6, -1.85, 3.68], 0.28), 0.03));
        } else {
            o.push(add(l.sphere([s * 0.58, -1.85, 3.68], 0.2), 0.03));
            for (y, z) in [(0.1, 1.2), (0.7, 1.3), (1.25, 1.4)] {
                let q = [[s * 1.36, y - 0.2, z + 0.45], [s * 1.42, y + 0.15, z], [s * 1.34, y - 0.15, z - 0.45]];
                o.push(sub(l.tube(&q, &[0.13]), 0.04));
            }
            o.push(sub(l.cone([s * 0.5, -2.2, 3.28], [s * 0.3, -3.0, 3.2], 0.07, 0.07), 0.02));
        }
    }
    // the stolen tulip
    let r = cfg.r_haft(0.33);
    let stem = [[1.7, -2.45, 2.7], [0.8, -2.6, 3.1], [0.0, -2.65, 3.25], [-0.9, -2.6, 3.1], [-1.7, -2.5, 2.6]];
    o.push(add(l.tube(&stem, &[r]), 0.08));
    tulip(cfg, &mut o, l.p(-2.0, -2.45, 2.05), l.dir(-0.45, 0.05, -1.0), 0.95);
    o.push(add(Leaf::new(l.p(0.9, -2.6, 3.05), l.dir(0.6, -0.5, -0.8), l.dir(0.0, -0.5, 1.0), 1.7, 0.55, cfg.pick(0.3, 0.45), 0.3), 0.1));
    o
}

/// Paving laid in rings round the fountain, and petals on it.
fn plaza(cfg: &Cfg) -> Vec<Op> {
    let w = cfg.pick(0.2, 0.3);
    let mut o = vec![ground(base_dims(DIAM).2, 1.0, move |x, y| {
        let (x, y) = (x - POOL.0, y - POOL.1);
        let d = x.hypot(y) - (CURB + 0.95);
        let ring = (d / 2.3).floor();
        let mid = (ring + 0.5) * 2.3 + CURB + 0.95;
        let step = TAU / (TAU * mid / 3.2).round().max(3.0);
        let a = y.atan2(x) / step + 0.5 * ring;
        let across = (0.5 - (a - a.floor() - 0.5).abs()) * step * mid;
        let along = 1.15 - (d - (ring + 0.5) * 2.3).abs();
        let worn = 0.07 * (ring * 7.1 + a.floor() * 3.7).sin();
        0.25 + (0.25 + worn) * smoothstep(0.4 * w, 1.7 * w, across.min(along))
    })];
    let t = cfg.pick(0.3, 0.42);
    for (i, (x, y)) in [(-4.7, -6.3), (-2.2, -8.6), (6.9, -6.4), (-7.6, -3.4), (9.2, -2.3), (0.6, -9.6), (-5.6, -2.0)].into_iter().enumerate() {
        let k = i as f64;
        let m = rot(12.0 * (k * 2.0).sin(), 14.0 * (k * 1.3).cos(), 57.0 * k);
        o.push(add(Ellipsoid(at(x, y, 0.55), v(0.8, 0.55, t), m), 0.08));
    }
    o
}

/// What lies on the clothes: belt and purse, knot and fringe of the shawl, the darn, the strap of the tray.
fn trimmings(cfg: &Cfg) -> Vec<Op> {
    let (gown, cloth) = (dress(cfg), shawl(cfg));
    let mut o = vec![add(gown.band(-180.0, 180.0, 16.9, 0.2, cfg.pick(0.34, 0.5)), 0.06)];
    // purse on the belt, at her right hip
    let hook = gown.on(-72.0, 16.6, 0.2).0;
    let (c, n) = gown.on(-72.0, 13.3, 0.55);
    o.push(add(curve(&[hook, gown.on(-72.0, 15.4, 0.35).0, c + UP * 0.9], &[cfg.pick(0.32, 0.48)]), 0.08));
    o.push(add(Ellipsoid(c, v(0.95, 0.78, 1.1), basis(UP, n)), 0.1));
    o.push(add(hoop(c + UP * 0.92, UP, 0.42, cfg.pick(0.26, 0.4)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(c + UP * 1.0, c + UP * 1.6 + UP.cross(n) * (s * 0.4) + n * 0.15, 0.36, cfg.pick(0.3, 0.45)), 0.08));
    }
    // knot of the shawl and its two ends
    let (c, n) = cloth.on(0.0, 19.0, 0.2);
    o.push(add(Ellipsoid(c, v(0.62, 0.5, 0.52), basis(UP, n)), 0.12));
    for s in [-1.0, 1.0] {
        let e = gown.on(s * 17.0, 17.5, 0.5).0;
        o.push(add(curve(&[c, gown.on(s * 11.0, 18.3, 0.6).0, e], &[cfg.pick(0.34, 0.45), 0.46, cfg.pick(0.5, 0.55)]), 0.1));
    }
    // rolled edge and fringe
    let edge: Vec<V3> = arange(-180.0, 181.0, 6.0).map(|a| cloth.on(a, shawl_edge(a) + 0.1, -0.05).0).collect();
    o.push(add(Tube::new(&edge, &vec![cfg.pick(0.26, 0.4); edge.len()], true), 0.05));
    let step = cfg.pick(9.0, 20.0);
    for a in arange(step * 3.0, 181.0, step) {
        for s in [-1.0, 1.0] {
            if s < 0.0 && a > 179.0 {
                continue; // the point of the shawl has one tassel
            }
            // hangs down the shawl's own line, into the dress or the sleeve below it
            let p = cloth.on(s * a, shawl_edge(a) + 0.1, -0.1).0;
            let q = gown.on(s * a, shawl_edge(a) - 1.0, 0.25).0;
            o.push(add(curve(&[p, mix(p, q, 0.5) + (p - q).perp(UP) * 0.2, q], &[cfg.pick(0.27, 0.45), cfg.pick(0.27, 0.45)]), 0.05));
        }
    }
    // darned place on her right shoulder blade: threads over and under
    if !cfg.fdm {
        for t in linspace(-1.0, 1.0, 5) {
            let (a, z) = (-148.0 + 13.0 * t, 19.6 + 0.75 * t);
            o.push(add(curve(&cloth.line(&[(a, 18.7), (a + 1.0, 19.6), (a, 20.5)], 0.04), &[0.14]), 0.03));
            o.push(add(curve(&cloth.line(&[(-163.0, z), (-148.0, z + 0.05), (-133.0, z)], 0.1), &[0.14]), 0.03));
        }
    }
    // strap of the tray: from both ends up to the shoulders and round the neck
    let mut line = Vec::new();
    let tie = |s: f64| TRAY + v(s * (TRAY_E[0] - 0.1), 1.3, 0.45);
    line.push(tie(-1.0));
    line.extend(cloth.line(&[(-30.0, 20.2), (-50.0, 22.1), (-105.0, 22.7), (-150.0, 22.75), (180.0, 22.75), (150.0, 22.75), (105.0, 22.7), (50.0, 22.1), (30.0, 20.2)], 0.12));
    line.push(tie(1.0));
    o.push(add(curve(&line, &[cfg.pick(0.38, 0.52)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(tie(s), cfg.pick(0.5, 0.6)), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = plaza(cfg);
    ops.extend(fountain(cfg));
    ops.extend(tray(cfg));
    ops.extend(clothes(cfg));
    ops.extend(body(cfg, &j));
    ops.extend(trimmings(cfg));
    ops.extend(head(cfg, &j));
    ops.extend(plait(cfg, &Local(j.head, j.rh, j.hs), &shawl(cfg)));
    ops.extend(offered(cfg, j.hand[-1.0]));
    ops.extend(bucket(cfg));
    ops.extend(duck(cfg));
    let f: Field = field(cfg, &ops, 0.112);
    Ok(finish(cfg, f, DIAM)?.into())
}
