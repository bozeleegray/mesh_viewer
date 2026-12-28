//! Minotaur, Large, 50 mm base: a bull-headed brute standing its ground in the labyrinth, head lowered
//! and horns forward, bellowing, its right fist round the haft of a great double-bitted axe planted on
//! the floor beside it and its left fist raised in a guard beside the head, elbow flung out and back.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::prims::Plate;
use crate::kits::{biped, bones, ogre, parts, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Places on the head: roots of the forelock, the curves of the horns, the nose and the poll.
pub struct Marks {
    curls: Vec<V3>,
    horns: Vec<[V3; 3]>,
    nose: V3,
    top: V3,
}

/// Bull head facing local -Y. Returns (body ops, detail ops, marks).
pub fn bull_head_ops(cfg: &Cfg, c: V3, rrr: M3, s: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>, Marks) {
    let cc = c;
    // short, blunt muzzle
    let sq = |q: V3| v(q[0], if q[1] > -1.5 { q[1] } else { -1.5 + (q[1] + 1.5) * 0.68 }, q[2]);
    let pp = |q: V3| cc + rrr * sq(q) * s;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(pp(q), rad * s, rr.map_or(rrr, |rr| rrr * rr));
    let (mut body, mut det) = (Vec::new(), Vec::new());
    // cranium broad flat forehead to the poll upper muzzle muzzle, deep and broad wide nose pad
    body.push(add(ee(v(0.0, 0.2, 0.4), v(2.5, 2.6, 2.3), None), 0.0));
    body.push(add(ee(v(0.0, -1.2, 1.3), v(2.3, 1.6, 1.1), None), 0.7));
    body.push(add(ee(v(0.0, -3.0, -0.4), v(1.75, 1.9, 1.45), None), 0.9));
    body.push(add(ee(v(0.0, -4.6, -0.9), v(1.9, 1.3, 1.4), None), 0.6));
    body.push(add(ee(v(0.0, -5.6, -1.0), v(2.0, 0.6, 1.3), None), 0.4));
    for sx in [-1.0, 1.0] {
        // brow over the side-set eye cheek / masseter nostril wing
        body.push(add(ee(v(sx * 1.85, -1.6, 0.45), v(0.75, 0.9, 0.65), None), 0.4));
        body.push(add(ee(v(sx * 1.9, -0.4, -0.9), v(0.95, 1.6, 1.3), None), 0.6));
        body.push(add(ee(v(sx * 1.3, -5.0, -0.8), v(0.65, 0.75, 0.7), None), 0.3));
    }
    // lower jaw, hinged behind the cheek and dropped for the bellow
    let piv = v(0.0, -0.6, -1.2);
    let rj = rot(jaw_open, 0.0, 0.0);
    let jt = |q: V3| pp(piv + rj * (q - piv));
    body.push(sub(Ellipsoid(pp(v(0.0, -4.3, -1.9)), v(1.25, 2.2, 0.45) * s, rrr * rot(jaw_open * 0.5, 0.0, 0.0)), 0.15));
    // lower lip rim
    body.push(add(Ellipsoid(jt(v(0.0, -2.6, -2.15)), v(1.45, 2.3, 0.75) * s, rrr * rj), 0.5));
    body.push(add(Ellipsoid(jt(v(0.0, -4.4, -2.1)), v(1.1, 1.0, 0.6) * s, rrr * rj), 0.4));
    body.push(add(Ellipsoid(jt(v(0.0, -4.3, -1.62)), v(1.0, 0.5, 0.32) * s, rrr * rj), 0.2));
    // tongue lying in the floor of the mouth, behind the lip, its tip curled up against the lower teeth
    // median groove of the tongue
    det.push(add(Ellipsoid(jt(v(0.0, -2.9, -1.72)), v(0.72, 1.25, 0.26) * s, rrr * rj * rot(-6.0, 0.0, 0.0)), 0.12));
    det.push(add(Ellipsoid(jt(v(0.0, -3.85, -1.6)), v(0.55, 0.38, 0.22) * s, rrr * rj), 0.08));
    det.push(sub(Cone(jt(v(0.0, -2.0, -1.47)), jt(v(0.0, -3.8, -1.37)), 0.07 * s, 0.07 * s), 0.03));
    for sx in [-1.0, 1.0] {
        // flat grinding teeth showing in the gape
        for k in 0..3 {
            det.push(add(Ellipsoid(pp(v(sx * 0.95, -4.0 - 0.55 * k as f64, -1.85)), v(0.28, 0.25, 0.22) * s, rrr), 0.04));
        }
    }
    // nostrils, eyes, brows
    for sx in [-1.0, 1.0] {
        det.push(sub(Ellipsoid(pp(v(sx * 0.8, -6.15, -0.75)), v(0.42, 0.35, 0.3) * s, rrr * rot(0.0, 0.0, sx * 30.0)), 0.12));
        det.push(add(Sphere(pp(v(sx * 2.15, -2.0, 0.25)), 0.5 * s), 0.08)); // eye
        det.push(add(ee(v(sx * 2.1, -2.05, 0.68), v(0.62, 0.55, 0.22), None), 0.12)); // heavy upper lid
        // nose-pad crease
        det.push(sub(Cone(pp(v(sx * 0.9, -6.1, -1.4)), pp(v(sx * 0.2, -6.15, -1.75)), 0.08 * s, 0.08 * s), 0.04));
    }
    det.push(sub(Cone(pp(v(0.0, -6.15, -0.6)), pp(v(0.0, -6.1, -1.7)), 0.1 * s, 0.1 * s), 0.05)); // median groove of the nose
    // horizontal ears below the horn roots
    for sx in [-1.0, 1.0] {
        let (b0, tip) = (pp(v(sx * 2.3, 0.3, 0.9)), pp(v(sx * 4.1, 0.7, 0.4)));
        det.push(add(Cone(b0, tip, 0.85 * s, cfg.r_feature(0.3)), 0.3));
        // ear cup, opening forward
        det.push(sub(Ellipsoid(b0 + (tip - b0) * 0.55 + rrr * v(0.0, -0.38, 0.0) * s, v(0.85, 0.3, 0.42) * s, rrr), 0.1));
    }
    // horns: thick roots on the poll, sweeping out, forward and up, ringed near the base
    let mut horns = Vec::new();
    for sx in [-1.0, 1.0] {
        let (h0, h1, h2) = (pp(v(sx * 1.6, -0.5, 1.9)), pp(v(sx * 6.0, -0.6, 2.6)), pp(v(sx * 6.6, -2.8, 6.2)));
        det.extend(oval_horn_ops(cfg, h0, h1, h2, 1.45 * s, rrr * UP, 0.7, 28));
        horns.push([h0, h1, h2]);
    }
    let curls = linspace(-1.2, 1.2, 5)
        .flat_map(|x| [-1.4, -0.7, 0.0].into_iter().map(move |y| pp(v(x, y, 2.0 + 0.25 * (3.0 * x).cos()))))
        .collect::<Vec<_>>();
    (body, det, Marks { curls, horns, nose: pp(v(0.0, -6.1, -1.0)), top: pp(v(0.0, -0.6, 1.8)) })
}

/// Horn along a quadratic Bezier with an oval cross-section (flattened along up, the poll's normal),
/// tapering to a point; flattening eases toward round at the tip.
fn oval_horn_ops(cfg: &Cfg, h0: V3, h1: V3, h2: V3, r0: f64, up: V3, flat: f64, n: usize) -> Vec<Op> {
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| h0 * (1.0 - t).powi(2) + h1 * (2.0 * (1.0 - t) * t) + h2 * (t * t)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for (i, t) in ts[..ts.len() - 2].iter().copied().enumerate() {
        let tg = (pts[i + 1] - pts[i]).unit();
        let seg = (pts[i + 1] - pts[i]).len();
        let r = (r0 * (1.0 - t).powf(1.15)).max(cfg.tip(0.2));
        let fl = flat + (1.0 - flat) * t;
        ops.push(add(Ellipsoid(pts[i], v(r, r * fl, seg * 1.1 + 0.1), basis(tg, up)), 0.25));
    }
    ops.push(add(
        Cone(
            pts[pts.len() - 3],
            pts[pts.len() - 1] + (pts[pts.len() - 1] - pts[pts.len() - 2]).unit() * 0.2,
            (r0 * (1.0 - ts[ts.len() - 3]).powf(1.15)).max(cfg.tip(0.2)),
            cfg.tip(0.16),
        ),
        0.1,
    ));
    ops
}

/// Shaggy fetlock over a cloven hoof standing on the ground plane g. Returns (ops, det).
pub fn hoof_ops(cfg: &Cfg, ankle: V3, fwd: V3, g: f64, s: f64) -> [Vec<Op>; 2] {
    let a = ankle;
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(UP);
    let bb = basis(UP, f);
    let c = v(a[0], a[1], g) + f * 0.8 * s;
    // pastern fetlock joint
    let ops = vec![
        add(Cone(a, c + v(0.0, 0.0, 2.3 * s) - f * 0.6 * s, 2.15 * s, 1.95 * s), 0.8),
        add(Ellipsoid(a - f * 1.4 * s - v(0.0, 0.0, 0.6 * s), v(1.4, 1.3, 1.6) * s, bb), 0.7),
    ];
    let mut det = Vec::new();
    for sxx in [-1.0, 1.0] {
        // two claws of the cloven hoof, flat-soled, toes rounded
        let q = c + sd * sxx * 1.05 * s;
        det.push(add(Ellipsoid(q + v(0.0, 0.0, 0.9 * s), v(1.15, 2.2, 1.35) * s, bb * rot(-12.0, 0.0, 0.0)), 0.25));
        det.push(add(Ellipsoid(q + f * 0.9 * s + v(0.0, 0.0, 0.35 * s), v(0.95, 1.2, 0.6) * s, bb), 0.3));
    }
    det.push(sub(Cuboid(c + f * 1.6 * s + v(0.0, 0.0, 0.9 * s), v(0.14, 1.6, 1.6) * s, 0.05, bb), 0.06)); // the cleft
    det.push(add(Ring(c + v(0.0, 0.0, 2.25 * s), UP, 1.95 * s, cfg.r_feature(0.22)), 0.1)); // coronet band
    for sxx in [-1.0, 1.0] {
        // dewclaws behind
        det.push(add(Ellipsoid(a - f * 2.4 * s + sd * sxx * 0.8 * s - v(0.0, 0.0, 1.3 * s), v(0.45, 0.5, 0.55) * s, bb), 0.12));
    }
    [ops, det]
}

/// Double-bitted greataxe from its butt (on the floor) to the top of the haft.
fn greataxe(cfg: &Cfg, f: &mut Field, butt: V3, top: V3, blade_dir: V3) -> V3 {
    let (butt, top) = (butt, top);
    let ax = (top - butt).unit();
    let bd = (blade_dir - ax * blade_dir.dot(ax)).unit();
    let ll = (top - butt).len();
    let rs = cfg.r_haft(0.78);
    biped::tube(f, &linspace(0.0, ll, 8).map(|t| butt + ax * t).collect::<Vec<_>>(), &[rs; 8], 0.0, false);
    f.add(Cone(butt - ax * 0.05, butt + ax * 1.4, rs * 1.3, rs * 1.15), 0.08); // bronze butt cap
    f.add(Ring(butt + ax * 1.5, ax.unit(), rs * 1.15, cfg.r_feature(0.22)), 0.05);
    pose::grip_wrap(f, butt + ax * (ll * 0.55), ax, 5.0, rs, 6.0, 1.0);
    // head: socket with collars, two crescent bits bevelled to the edge, a top spike
    let hc = top - ax * 3.2;
    f.add(Cone(hc - ax * 2.6, hc + ax * 2.8, rs * 1.35, rs * 1.25), 0.08);
    for z in [-2.6, 2.8] {
        f.add(Ring(hc + ax * z, ax.unit(), rs * 1.35, cfg.r_feature(0.25)), 0.04);
    }
    let (t_body, t_edge) = (cfg.pick(1.2, 1.6), cfg.pick(0.5, 1.1));
    for sg in [-1.0, 1.0] {
        let vv = bd * sg;
        // the bit: narrow at the socket, flaring to a long crescent edge, points swept back
        let mut poly = vec![(-1.3, 0.5), (-1.9, 2.4)];
        poly.extend(linspace(-1.25, 1.25, 11).map(|t| (5.6 * t.sin(), 2.2 + 4.0 * t.cos().powf(0.6))));
        poly.extend([(1.9, 2.4), (1.3, 0.5)]);
        let sharp: Vec<bool> = (0..15).map(|i| (1..13).contains(&i)).collect();
        f.add(Plate::new(hc, ax, vv, &poly, t_body).beveled(t_edge, 1.6, &sharp), 0.08);
        if !cfg.fdm {
            // an engraved line following the edge
            let pts = linspace(-1.1, 1.1, 9)
                .map(|t| hc + ax * (4.4 * t.sin()) + vv * (2.2 + 3.0 * t.cos().powf(0.6)))
                .collect::<Vec<_>>();
            let nrm = ax.cross(vv);
            for e in [-1.0, 1.0] {
                for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(q0 + nrm * e * t_body * 0.5, q1 + nrm * e * t_body * 0.5, 0.11, 0.11), 0.03);
                }
            }
        }
    }
    f.add(Cone(top - ax * 0.4, top + ax * 2.4, rs * 1.15, cfg.tip(0.2)), 0.06); // top spike
    hc
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 331;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.16);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso: V-shaped, slab pectorals, six-pack, flaring lats, trapezius hump into the bull neck
    // ribcage, broad waist, narrower pelvis trapezius hump thick bull neck
    ops.push(add(Ellipsoid(v(0.0, -0.4, zz(33.0)), v(8.4, 5.6, 6.2), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, 0.2, zz(25.5)), v(5.6, 4.2, 4.6), M3::ID), 2.0));
    ops.push(add(Ellipsoid(v(0.0, 0.9, zz(20.5)), v(6.2, 4.6, 3.8), M3::ID), 2.0));
    ops.push(add(Ellipsoid(v(0.0, 2.4, zz(39.0)), v(6.8, 4.6, 4.0), M3::ID), 2.2));
    ops.push(add(Ellipsoid(v(0.0, -1.6, zz(41.5)), v(4.8, 4.6, 3.8), rot(-25.0, 0.0, 0.0)), 1.6));
    for sx in [-1.0, 1.0] {
        // pectoral slab shoulder trapezius slope lats flaring obliques shoulder blades spinal erectors glutes
        ops.push(add(Ellipsoid(v(sx * 3.7, -4.3, zz(33.8)), v(3.9, 2.0, 3.0), rot(0.0, sx * 8.0, 0.0)), 1.2));
        ops.push(add(Sphere(v(sx * 9.4, 0.4, zz(37.4)), 3.8), 2.0));
        ops.push(add(Cone(v(sx * 2.4, 1.0, zz(42.4)), v(sx * 8.4, 0.9, zz(38.8)), 2.8, 2.4), 2.0));
        ops.push(add(Ellipsoid(v(sx * 6.8, 1.9, zz(31.0)), v(2.3, 3.2, 5.2), M3::ID), 2.2));
        ops.push(add(Ellipsoid(v(sx * 5.2, -2.6, zz(25.4)), v(1.6, 2.4, 3.2), M3::ID), 1.4));
        ops.push(add(Ellipsoid(v(sx * 4.3, 4.9, zz(34.0)), v(3.0, 1.4, 4.0), rot(0.0, 0.0, sx * 10.0)), 1.4));
        ops.push(add(Ellipsoid(v(sx * 2.0, 4.0, zz(26.0)), v(1.6, 1.5, 5.5), M3::ID), 1.4));
        ops.push(add(Ellipsoid(v(sx * 3.2, 3.6, zz(19.2)), v(3.3, 2.8, 3.4), M3::ID), 1.4));
        for k in 0..3 {
            // rectus abdominis segments
            ops.push(add(
                Ellipsoid(v(sx * 1.25, -3.75 + 0.15 * k as f64, zz(29.4 - 2.45 * k as f64)), v(1.2, 0.7, 1.05), M3::ID),
                0.5,
            ));
        }
        for k in 0..3 {
            // serratus fingers on the flank
            ops.push(add(
                Ellipsoid(
                    v(sx * 6.4, -3.2 + 0.4 * k as f64, zz(32.0 - 1.6 * k as f64)),
                    v(0.9, 1.0, 0.6),
                    rot(0.0, sx * 30.0, 0.0),
                ),
                0.5,
            ));
        }
    }
    // head, lowered on the neck
    let head_c = v(0.0, -4.8, zz(46.0));
    let head_r = rot(9.0, 0.0, 0.0) * rot(0.0, 0.0, 8.0);
    let (hb, hd, hinfo) = bull_head_ops(cfg, head_c, head_r, 1.35, 18.0);
    ops.extend(hb);
    det.extend(hd);
    // legs: wide braced stance, left leg forward
    let legs = Pair([
        [v(-4.6, 0.8, zz(19.8)), v(-5.8, 1.6, zz(11.6)), v(-6.6, 4.4, zz(5.2))],
        [v(4.6, 0.0, zz(19.8)), v(5.6, -3.6, zz(11.8)), v(6.0, -3.0, zz(5.2))],
    ]);
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(ogre::leg(jt, sx));
        let [ho, hd2] = hoof_ops(cfg, jt[2], v(0.12 * sx, -1.0, 0.0), hh + 0.1, 1.3);
        ops.extend(ho);
        det.extend(hd2);
    }
    // arms: right fist round the planted axe, left fist drawn back
    let arms = Pair([
        [v(-9.4, 0.4, zz(37.4)), v(-12.4, 1.2, zz(28.2)), v(-12.2, -2.4, zz(21.6))],
        [v(9.4, 0.4, zz(37.4)), v(15.2, 3.2, zz(30.4)), v(14.8, -3.4, zz(35.0))],
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend(ogre::arm(arms[sx], sx));
    }
    // left fist raised in a guard beside the head, elbow flung out and back, knuckles up and forward
    ops.extend(ogre::fist(v(14.5, -5.0, zz(36.2)), v(-0.1, -0.7, 0.7), v(0.95, 0.0, 0.3), 1.15));
    let butt = v(-13.6, -6.4, hh + 0.2);
    let top = v(-12.4, -2.0, zz(47.0));
    let ax = (top - butt).unit();
    let grip_c = butt + ax * ((zz(20.4) - butt[2]) / ax[2]);
    let grip = ogre::grip(cfg, grip_c, ax, v(-1.0, 0.1, 0.25), cfg.r_haft(0.78), Some(arms[-1.0][2]), 1.0);
    // tail: from the sacrum, hanging behind the legs, ending in a tuft
    let tail0 = v(0.0, 5.2, zz(21.5));
    ops.extend(bones::bezier_tube(tail0, v(0.6, 8.4, zz(17.0)), v(1.6, 8.0, zz(7.5)), 0.95, 0.55, 10, 0.4));
    // field
    let boxes = [ops_bounds(&ops), ops_bounds(&det), ops_bounds(&grip)];
    let (lo, hi) = boxes.into_iter().fold(boxes[0], |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let (lo, hi) = (lo - V3::splat(2.0), hi + V3::splat(2.0));
    let mut lo = lo.min(butt - V3::splat(2.5));
    let hi = hi.max(top + V3::splat(4.0));
    lo[0] = lo[0].min(-21.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    // hide: faint large-scale variation
    let (n_a, n_b) = (Noise3::new(5.0, seed), Noise3::new(1.2, seed + 1));
    f.ripple(0.8, |p| 0.18 * n_a.at(p) + 0.025 * n_b.at(p));
    f.apply_each(&det);
    f.apply_each(&grip);
    // curly forelock between the horns
    for &q0 in &hinfo.curls {
        let Some(q) = f.surface_point(q0 - head_r * v(0.0, 0.0, 2.5), head_r * UP, 6.0) else { continue };
        f.add(
            Ring(q + rng.normal3(0.0, 0.12), (rng.normal3(0.0, 1.0) + v(0.0, 0.0, 1.5)).unit(), 0.42, cfg.r_feature(0.22)),
            0.08,
        );
    }
    // horn rings near the roots: raised oval growth ridges, irregularly spaced, plus fine lengthwise grain
    let hup = head_r * UP;
    for &[h0, h1, h2] in &hinfo.horns {
        for t in [0.07_f64, 0.13, 0.2, 0.26, 0.34] {
            let c = h0 * (1.0 - t).powi(2) + h1 * (2.0 * (1.0 - t) * t) + h2 * (t * t);
            let tg = ((h1 - h0) * (1.0 - t) + (h2 - h1) * t).unit();
            let r = 1.45 * 1.35 * (1.0 - t).powf(1.15);
            let fl = 0.7 + 0.3 * t;
            f.add(Ellipsoid(c, v(r + 0.12, r * fl + 0.12, 0.28), basis(tg, hup)), 0.12);
        }
        if !cfg.fdm {
            for a in linspace(0.0, 2.0 * PI, 10 + 1).take(10) {
                let mut gp = Vec::new();
                for t in linspace(0.38, 0.8, 6) {
                    let c = h0 * (1.0 - t).powi(2) + h1 * (2.0 * (1.0 - t) * t) + h2 * (t * t);
                    let tg = ((h1 - h0) * (1.0 - t) + (h2 - h1) * t).unit();
                    let bb = basis(tg, hup);
                    let r = 1.45 * 1.35 * (1.0 - t).powf(1.15);
                    gp.push(c + bb * v(r * a.cos(), r * (0.7 + 0.3 * t) * a.sin(), 0.0));
                }
                for (q0, q1) in gp.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(q0, q1, 0.07, 0.07), 0.02);
                }
            }
        }
    }
    // nose ring through the septum
    let nz = hinfo.nose;
    f.add(Ring(nz + head_r * v(0.0, -0.25, -1.05), (head_r * v(1.0, 0.0, 0.0)).unit(), 0.95, cfg.r_haft(0.3)), 0.05);
    // tail tuft
    let tt = v(1.6, 8.0, zz(7.5));
    for i in 0..9 {
        let a = 2.0 * PI * i as f64 / 9.0;
        let d = v(a.cos() * 0.5, a.sin() * 0.5, -1.0).unit();
        f.add(Cone(tt + d * 0.3, tt + d * rng.uniform(2.4, 3.4), cfg.r_feature(0.55), cfg.tip(0.12)), 0.25);
    }
    // shaggy fetlocks: long hair hanging over the hoof tops
    for aa in [legs[1.0][2], legs[-1.0][2]] {
        for i in 0..16 {
            let a = 2.0 * PI * i as f64 / 16.0 + rng.uniform(-0.1, 0.1);
            let d = v(a.cos(), a.sin(), 0.0);
            let q0 = aa + d * 2.0 + v(0.0, 0.0, 0.4);
            f.add(Cone(q0, q0 + d * 0.6 + v(0.0, 0.0, -rng.uniform(1.8, 2.6)), cfg.r_feature(0.5), cfg.tip(0.14)), 0.2);
        }
    }
    // coarse hair: chest, belly line, forearms
    {
        let dirs = ogre::cone_dirs(v(0.0, -1.0, 0.05), 30.0, 80, &mut rng);
        ogre::hair_patch(cfg, &mut f, v(0.0, -1.0, zz(34.0)), &dirs, v(0.0, 0.0, -1.0), &mut rng, 1.0);
    }
    {
        let dirs = ogre::cone_dirs(v(0.0, -1.0, -0.1), 12.0, 22, &mut rng);
        ogre::hair_patch(cfg, &mut f, v(0.0, -1.5, zz(24.0)), &dirs, v(0.0, 0.0, -1.0), &mut rng, 0.8);
    }
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        let (ee, ww) = (jt[1], jt[2]);
        for t in linspace(0.15, 0.85, 6) {
            {
                let dirs = ogre::cone_dirs(v(sx, -0.3, 0.2).perp(ww - ee), 55.0, 7, &mut rng);
                ogre::hair_patch(cfg, &mut f, ee + (ww - ee) * t, &dirs, ww - ee, &mut rng, 0.8);
            }
        }
    }
    // muscle separations: down the sternum and between the abdominal segments
    for [z0, z1] in [[zz(37.0), zz(30.5)], [zz(30.0), zz(23.0)]] {
        let p0 = f.surface_point(v(0.0, 0.0, z0), v(0.0, -1.0, 0.0), 12.0);
        let p1 = f.surface_point(v(0.0, 0.0, z1), v(0.0, -1.0, 0.0), 12.0);
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.sub(Cone(p0 + v(0.0, 0.15, 0.0), p1 + v(0.0, 0.15, 0.0), 0.3, 0.3), 0.2);
        }
    }
    for k in 0..2 {
        let z = zz(28.2 - 2.45 * k as f64);
        let pa = f.surface_point(v(-2.4, 0.0, z), v(0.0, -1.0, 0.0), 12.0);
        let pb = f.surface_point(v(2.4, 0.0, z), v(0.0, -1.0, 0.0), 12.0);
        if let (Some(pa), Some(pb)) = (pa, pb) {
            f.sub(Cone(pa + v(0.0, 0.12, 0.0), pb + v(0.0, 0.12, 0.0), 0.22, 0.22), 0.15);
        }
    }
    // thighs: separations between quadriceps, vastus medialis, IT band and hamstrings; calf split
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        let [hp, kk, aa] = jt;
        let th = kk - hp;
        let (fr, out) = (v(0.0, -1.0, 0.0).perp(th), v(sx, 0.0, 0.0).perp(th));
        for [ang, t0, t1, r] in
            [[-0.35_f64, 0.3_f64, 0.92_f64, 0.26_f64], [0.55, 0.35, 0.95, 0.24], [1.55, 0.3, 0.9, 0.3], [2.6, 0.4, 0.95, 0.26]]
        {
            // quadriceps / vastus medialis (teardrop line) rectus femoris / vastus lateralis IT band groove down the outer thigh biceps femoris / semitendinosus at the back
            let mut gpts = Vec::new();
            for t in linspace(t0, t1, 7) {
                let d = fr * ang.cos() + out * ang.sin();
                if let Some(q) = f.surface_point(hp + th * t, d, 9.0) {
                    gpts.push(q + d * 0.12);
                }
            }
            for (q0, q1) in gpts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(q0, q1, r, r), 0.25);
            }
        }
        let sh = aa - kk;
        let frs = v(0.0, -1.0, 0.0).perp(sh);
        let calf = linspace(0.12, 0.45, 5).filter_map(|t| f.surface_point(kk + sh * t, -frs, 8.0));
        let cpts = calf.map(|q| q - frs * 0.1).collect::<Vec<_>>();
        for (q0, q1) in cpts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(q0, q1, 0.2, 0.2), 0.2); // between the two heads of the calf
        }
        for t in linspace(0.2, 0.9, 7) {
            // coarse hide hair over thigh and shin, lying downward
            let o = if t < 0.75 { hp + th * t } else { kk + sh * (t - 0.6) };
            {
                let dirs = ogre::cone_dirs(out, 160.0, 14, &mut rng);
                ogre::hair_patch(cfg, &mut f, o, &dirs, v(0.0, 0.0, -1.0), &mut rng, 0.9);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // hair over the hips and buttocks
        {
            let dirs = ogre::cone_dirs(v(sx * 0.6, 1.0, -0.2), 50.0, 26, &mut rng);
            ogre::hair_patch(cfg, &mut f, v(sx * 3.2, 2.0, zz(19.5)), &dirs, v(0.0, 0.2, -1.0), &mut rng, 0.9);
        }
    }
    // belt and hide kilt
    let mut belt = Vec::new();
    for a in arange(0.0, 360.0, 6.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        let dirv = v(a.cos(), a.sin(), 0.0);
        if let Some(p) = f.surface_point(v(0.0, 0.8, zz(22.2)), dirv, 9.0) {
            if p[0].hypot(p[1] - 0.8) < 7.5 {
                belt.push(p + dirv * 0.35);
            }
        }
    }
    if belt.len() > 4 {
        let ring = [&belt[..], &belt[..1]].concat();
        biped::tube(&mut f, &ring, &vec![cfg.r_haft(0.85); ring.len()], 0.3, false);
    }
    let buckle = belt.iter().copied().min_by(|a, b| (a[0] * a[0] - a[1]).total_cmp(&(b[0] * b[0] - b[1]))); // front of the belt
    if let Some(buckle) = buckle {
        let buckle = buckle + v(0.0, 0.35, 0.0);
        f.add(Ellipsoid(buckle + v(0.0, -0.7, 0.0), v(1.6, 0.55, 1.6), M3::ID), 0.2); // bronze disc
        f.add(Ring(buckle + v(0.0, -1.2, 0.0), v(0.0, 1.0, 0.0).unit(), 1.05, cfg.r_feature(0.22)), 0.05);
    }
    // hide wrap: overlapping strips hung all round the belt, flaring over the hips and thighs, ragged hems
    let tw = cfg.pick(0.45, 0.6);
    for (i, a) in
        arange(0.0, 360.0, 22.5).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>().into_iter().enumerate()
    {
        let dirv = v(a.cos(), a.sin(), 0.0);
        let pt = f.surface_point(v(0.0, 0.8, zz(21.4)), dirv, 12.0);
        let zb = zz(14.6 + 0.9 * (2.3 * i as f64 + 0.7).sin() + (if a.cos().abs() > 0.7 { 0.8 } else { 0.0 }));
        let pb = f.surface_point(v(0.0, 0.8, zb), dirv, 14.0);
        let (Some(pt), Some(pb)) = (pt, pb) else { continue };
        let lay = 0.25 * (i % 2) as f64; // alternate strips lie over their neighbours
        let q0 = pt + dirv * (0.25 + lay);
        let mut q1 = pb + dirv * (0.6 + lay);
        q1[2] = zb;
        let axx = (q0 - q1).unit();
        let tg = UP.cross(dirv).unit();
        let nr = axx.cross(tg).unit();
        let rff = M3([tg, nr, axx]);
        let ll = (q0 - q1).len();
        f.add(Cuboid(q0 + (q1 - q0) * 0.5, v(1.35, tw, ll / 2.0), 0.25, rff), 0.3);
        if !cfg.fdm {
            f.sub(Cone(q1 + tg * 0.2 + axx * 0.4, q1 + tg * 0.45 - axx * 0.2, 0.32, 0.32), 0.08); // notched hem
            for e in [-1.0, 1.0] {
                // stitched seam along each edge of the strip
                for t in linspace(0.2, 0.9, 5) {
                    f.sub(Sphere(q1 + (q0 - q1) * t + tg * e * 1.05 + nr * (tw + 0.05), 0.13), 0.02);
                }
            }
        }
    }
    // the greataxe, blades out to the right, held clear of the arm
    greataxe(cfg, &mut f, butt, top, v(-1.0, 0.25, 0.0));
    // keep everything above the floor
    f.floor(hh - 0.6);
    let tp = f.surface_point(hinfo.top + v(0.0, 0.0, -1.0), UP, 40.0).ok_or("no skin where tp belongs")?;
    let head_top = tp[2] - hh;
    let m_fig = f.to_solid()?;
    // labyrinth floor: a broken stretch of block wall behind, rubble and a skull
    let mut gops = Vec::new();
    let wall = [
        v(-12.0, 1.1, 4.2),
        v(-3.4, 1.1, 4.0),
        v(5.0, 1.1, 4.3),
        v(13.4, 1.1, 3.6),
        v(-7.8, 3.3, 4.0),
        v(0.8, 3.3, 4.2),
        v(9.2, 3.3, 3.0),
        v(-3.6, 5.5, 3.8),
    ];
    let mut blocks = Vec::new();
    for (i, V3([x, z, mut w])) in wall.iter().copied().enumerate() {
        let y = 15.6 + 0.25 * (i as f64).sin();
        if (x.abs() + w).hypot(y + 2.0) > r_top - 0.6 {
            w = (((r_top - 0.8).powi(2) - (y + 2.0).powi(2)).max(0.0).sqrt() - x.abs()).max(1.5);
        }
        let rb = rot(0.0, rng.uniform(-1.5, 1.5), rng.uniform(-2.0, 2.0));
        blocks.push((v(x, y, hh + z), v(w - 0.22, 2.0, 1.02), rb));
        gops.push(add(Cuboid(v(x, y, hh + z), v(w - 0.22, 2.0, 1.02), 0.3, rb), 0.0));
    }
    // mortar bedding: recessed between the courses and the blocks, crumbling where the wall is broken
    for (z, x0, x1) in [(1.1, -16.0, 16.6), (3.3, -11.6, 12.0), (5.5, -7.2, -0.1)] {
        gops.push(add(Cuboid(v((x0 + x1) / 2.0, 15.65, hh + z - 0.05), v((x1 - x0) / 2.0, 1.55, 1.1), 0.4, M3::ID), 0.15));
    }
    // a block fallen from the top course, lying tilted on the floor in front of the wall
    let fallen = (v(6.4, 10.2, hh + 1.45), v(3.4, 1.9, 1.02), rot(18.0, -9.0, 24.0));
    gops.push(add(Cuboid(fallen.0, fallen.1, 0.3, fallen.2), 0.0));
    blocks.push(fallen);
    for (c, r) in [([15.0, 10.0], 1.3), ([-15.5, 9.0], 1.0), ([9.0, -16.0], 0.9), ([-17.0, -4.0], 1.1)] {
        gops.push(add(
            Cuboid(
                v(c[0], c[1], hh + r * 0.6),
                v(r * 1.2, r, r * 0.7),
                0.25,
                rot(rng.uniform(-10.0, 10.0), 0.0, rng.uniform(0.0, 90.0)),
            ),
            0.0,
        ));
    }
    gops.extend(parts::small_skull(cfg, v(14.0, -9.0, hh + 1.7), -30.0, 12.0, 0.0, 0.85, false, None));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    // chips knocked out of the block edges and corners, and a pitted stone face
    for (c, e, rb) in blocks.iter().copied() {
        let (c, e) = (c, e);
        for _ in 0..4 {
            let mut sg = V3(std::array::from_fn(|_| rng.choice(&[-1.0, 1.0])));
            sg[rng.integers(0, 3) as usize] = rng.uniform(-0.8, 0.8);
            let q = c + rb * e.zip(sg, |a, b| a * b);
            ground.sub(
                Ellipsoid(q, V3(std::array::from_fn(|_| rng.uniform(0.45, 0.9))), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                    rot(r[0], r[1], r[2])
                }),
                0.15,
            );
        }
    }
    let n_s = Noise3::new(1.1, seed + 7);
    ground.ripple(0.6, |p| 0.07 * n_s.at(p));
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
