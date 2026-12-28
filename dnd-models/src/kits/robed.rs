//! Robes, bare limbs and hands of the robed figures of folklore (`detailed/yokai_kit.py`, the limbs and hands of
//! `rusalka.py`, the folded cloth and feathers of `tengu.py`), head and hair of `rusalka.py`. z = 0 is the base top while they are modeled.
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::human::{Pchip, bare_foot_ops};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{Cells, arclen, gradient};
use crate::kits::monster::yokai::{SKEW, axes, on};
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, smax, sub};
use std::f64::consts::PI;

/// Cloth round a leaning trunk. st: stations [z, cx, cy, rx, ry]. n folds of the depth `amp`, [z, depth] rising;
/// rag: depth of the torn hem.
pub fn robe(st: &[[f64; 5]], n: f64, amp: &[[f64; 2]], rag: f64, seed: f64, twist: f64) -> impl Prim + 'static {
    let mut st = st.to_vec();
    st.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (z0, z1) = (st[0][0], st[st.len() - 1][0]);
    let line = [1, 2, 3, 4].map(|i| Pchip::new(st.iter().map(|s| s[0]).collect(), st.iter().map(|s| s[i]).collect()));
    let (az, av): (Vec<f64>, Vec<f64>) = amp.iter().map(|a| (a[0], a[1])).unzip();
    let most = |i: usize| st.iter().map(|s| s[i]).fold(f64::MIN, f64::max);
    let least = |i: usize| st.iter().map(|s| s[i]).fold(f64::MAX, f64::min);
    let r = most(3).max(most(4)) + av.iter().copied().fold(f64::MIN, f64::max);
    let (lo, hi) = (v(least(1) - r, least(2) - r, z0 - 0.1), v(most(1) + r, most(2) + r, z1 + 0.1));
    let skin = move |p: V3| {
        let z = p[2].clamp(z0, z1);
        let [cx, cy, rx, ry] = [0, 1, 2, 3].map(|i| line[i].at(z));
        let (x, y) = ((p[0] - cx) / rx, (p[1] - cy) / ry);
        let a = y.atan2(x) + twist * (p[2] - z0);
        let w = (0.5 * n * a + 0.7 * (2.0 * a + seed).sin() + 0.25 * (0.6 * p[2] + seed).sin()).sin().abs();
        let d = ((x * x + y * y).sqrt() - 1.0) * rx.min(ry) + interp(p[2], &az, &av) * (0.8 - 1.5 * w.powf(0.8));
        let hem = z0 + rag * (0.5 + 0.5 * (7.0 * a + seed).sin() * (11.0 * a + 2.0 * seed).sin());
        smax(smax(d, hem - p[2], 0.25), p[2] - z1, 0.4) * 0.72
    };
    Func(skin, lo, hi)
}

/// Cord, hem or lapel laid on the surface through (center, direction) pairs.
pub fn seam(f: &mut Field, pts: &[(V3, V3)], r: f64, k: f64, lift: f64, n: usize) {
    let line = pts.iter().map(|&(c, d)| on(f, c, d, lift, 9.0)).collect::<Vec<_>>();
    f.add(limb(&line, &[r, r], n), k);
}

/// Bare, sinewy leg with a kneecap, shin, calf and toes.
pub fn leg(cfg: &Cfg, f: &mut Field, [hip, kn, an]: [V3; 3], fwd: V3, ground: f64, s: f64, thin: f64) {
    let d = (an - kn).unit();
    let front = v(fwd[0], fwd[1], 0.0).unit();
    let back = -front;
    f.add(limb(&[hip, (hip + kn) / 2.0, kn], &[1.5 * thin, 1.25 * thin, 0.92 * thin], 7), 0.4);
    f.add(Ellipsoid(kn - back * 0.3, v(0.72, 0.72, 0.85) * thin, M3::ID), 0.2);
    f.add(limb(&[kn, kn * 0.6 + an * 0.4 + back * 0.25, an], &[0.88 * thin, 0.95 * thin, 0.56], 7), 0.2);
    f.add(limb(&[kn - back * 0.55 + d * 0.8, an - back * 0.4 - d * 0.6], &[0.36, 0.3], 3), 0.2); // shin
    let (mut foot, detail) = bare_foot_ops(cfg, an, fwd, ground, s, 1.0);
    if !cfg.fdm {
        foot.extend(detail);
    }
    f.apply_ops(&foot);
    if cfg.fdm {
        let side = front.cross(UP);
        for x in [-0.55, 0.1, 0.65] {
            let p = v(an[0], an[1], ground + 0.5 * s) + front * 2.4 * s + side * x * s;
            f.add(limb(&[p, p + front * s], &[0.5, 0.48], 3), 0.1);
        }
    }
}

/// Bony arm: elbow knob, forearm with two tendons.
pub fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, s: f64) {
    f.add(limb(&[sh, (sh + el) / 2.0, el], &[0.98 * s, 0.82 * s, 0.68 * s], 6), 0.3);
    f.add(Sphere(el, 0.74 * s), 0.15);
    f.add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[0.7 * s, 0.84 * s, 0.52 * s], 6), 0.15);
    let m = axes(wr - el, SKEW);
    for side in [-0.42, 0.42] {
        let o = m.0[0] * side * s;
        f.add(limb(&[el * 0.7 + wr * 0.3 + o, wr + o * 0.7], &[0.36 * s, 0.3 * s], 3), 0.12);
    }
}

/// Cuts the rounded end of a cloth tube off at p (torn) and, on resin, hollows its mouth. r: radius of the tube there;
/// wall: thickness of the cloth, 0 for the usual one.
#[allow(clippy::too_many_arguments)]
pub fn open_end(cfg: &Cfg, f: &mut Field, p: V3, d: V3, r: f64, depth: f64, rag: f64, seed: f64, wall: f64) {
    for op in open_end_ops(cfg, p, d, r, depth, rag, seed, wall) {
        f.apply_ops(&[op]);
    }
}

/// `open_end` as cuts for a longer list.
pub fn open_end_ops(cfg: &Cfg, p: V3, d: V3, r: f64, depth: f64, rag: f64, seed: f64, wall: f64) -> Vec<Op> {
    let m = axes(d.unit(), SKEW);
    let wall = if wall > 0.0 { wall } else { cfg.pick(0.75, 1.15) };
    let e = r + 1.6;
    let (rag, fine) = (rag * cfg.pick(1.0, 0.45), cfg.pick(0.12, 0.0));
    let cut = move |q: V3| {
        let [x, y, z] = m.inv(q - p).0;
        let a = y.atan2(x);
        let edge = rag * (5.0 * a + seed).sin() * (3.0 * a + 2.0 * seed).sin() + fine * (13.0 * a).sin();
        ((edge - z) * 0.75).max(((x * x + y * y).sqrt() - e).max(z - r - 2.0))
    };
    let hollow = move |q: V3| {
        let [x, y, z] = m.inv(q - p).0;
        ((x * x + y * y).sqrt() - (r - wall) + 0.25 * (-z).clamp(0.0, 3.0)).max(-z - depth) * 0.9
    };
    let b = V3::splat(e + 1.8);
    let mut ops = vec![sub(Func(cut, p - b, p + b), cfg.pick(0.08, 0.3))];
    if !cfg.fdm {
        ops.push(sub(Func(hollow, p - b, p + b), 0.12));
    }
    ops
}

/// Folds of a `folded` tube: how many, how far they wind, a seed, and how soft their valleys are.
#[derive(Clone, Copy)]
pub struct Folds {
    pub n: f64,
    pub twist: f64,
    pub seed: f64,
    pub soft: f64,
}

/// Baggy cloth over a limb: a tube through pts (m steps from one to the next) of the radii rs with lengthwise folds of the
/// depths amp.
pub fn folded(pts: &[V3], rs: &[f64], amp: &[f64], m: usize, g: Folds) -> impl Prim + 'static {
    let q = spline(pts, 80);
    let steps = |a: &[f64]| linspace(0.0, 1.0, a.len()).collect::<Vec<_>>();
    let last = q.len() - 1;
    let along = linspace(0.0, 1.0, q.len()).map(|t| interp(t, &steps(amp), amp)).collect::<Vec<_>>();
    let base = limb(pts, rs, m);
    let d0 = (q[last] - q[0]).unit();
    let u = d0.cross(v(0.3, 1.0, 0.1)).unit();
    let w = d0.cross(u);
    let most = |a: &[f64]| a.iter().copied().fold(f64::MIN, f64::max);
    let pad = V3::splat(most(rs) + most(amp));
    let (lo, hi) = q.iter().fold((q[0], q[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let near = Cells::new(&q, 0.5);
    let skin = move |p: V3| {
        let [(i, _)] = near.nearest(p);
        let o = p - q[i];
        let t = i as f64 / last as f64;
        let a = o.dot(w).atan2(o.dot(u)) + g.twist * t;
        let fold = (0.5 * g.n * a + 0.6 * (2.0 * a + g.seed).sin() + 0.8 * (3.0 * t + g.seed).sin()).sin().hypot(g.soft);
        base.at(p) + along[i] * (0.75 - 1.5 * fold.sqrt())
    };
    Func(skin, lo - pad, hi + pad)
}

/// Slender hand: from the wrist along d, palm facing `palm`; curls = total bend (degrees) of each finger, index first.
/// thumb: 1 if the thumb lies on the side cross(palm, d), else -1.
#[allow(clippy::too_many_arguments)]
pub fn hand(cfg: &Cfg, wr: V3, d: V3, palm: V3, curls: [f64; 4], spread: f64, s: f64, thumb: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = palm.perp(d);
    let sd = pn.cross(d) * thumb;
    let r = cfg.pick(0.33, 0.56) * s;
    let c = wr + d * 0.95 * s;
    let mut ops = vec![
        add(Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
        add(Ellipsoid(c, v(0.92 * s, cfg.pick(0.46, 0.62) * s, 1.05 * s), M3([sd, pn, d])), 0.2),
    ];
    for (i, ln) in [0.85, 0.95, 0.88, 0.7].into_iter().enumerate() {
        let i_ = i as f64;
        let mut p = c + sd * (0.68 - 0.46 * i_) * s + d * (0.72 - 0.06 * (i_ - 1.0).abs()) * s;
        let f = (d + sd * spread * (1.5 - i_)).unit();
        let mut pts = vec![p];
        for (bend, part) in [(0.2, 1.0), (0.55, 0.72), (1.0, 0.55)] {
            let b = curls[i].to_radians() * bend;
            p = p + (f * b.cos() + pn * b.sin()) * ln * part * s;
            pts.push(p);
        }
        ops.push(add(limb(&pts, &[r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05));
    }
    let p = wr + d * 0.55 * s + sd * 0.55 * s;
    let line = [p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s];
    ops.push(add(limb(&line, &[r * 1.25, r * 1.1, r * 0.92], 3), 0.1));
    ops
}

/// Feather from root along d, blade normal n: length l, half width w, half thickness t, bending toward n at the tip.
#[allow(clippy::too_many_arguments)]
pub fn feather(
    cfg: &Cfg,
    root: V3,
    d: V3,
    n: V3,
    l: f64,
    w: f64,
    t: f64,
    bend: f64,
    ridge: f64,
    barb: f64,
) -> impl Prim + 'static {
    let d = d.unit();
    let n = n.perp(d);
    let s = n.cross(d);
    let barb = cfg.pick(barb, 0.0);
    let blade = move |p: V3| {
        let q = p - root;
        let (a, b, c) = (d.dot(q), s.dot(q), n.dot(q));
        let u = (a / l).clamp(0.0, 1.0);
        let c = c - bend * u * u;
        let end = (1.0 - 0.92 * ((u - 0.68) / 0.32).clamp(0.0, 1.0).powi(2)).sqrt();
        let width = w * (0.6 + 0.4 * (PI / 2.0 * (u / 0.45).clamp(0.0, 1.0)).sin()) * end;
        let half = t + ridge * (-(b / 0.17).powi(2)).exp() + barb * (2.0 * PI * (a - 1.1 * b.abs()) / 0.75).sin();
        let g = smax(b.abs() - width, (a - l).max(-a - 0.2), 0.2);
        smax(g * 0.8, (c.abs() - half) * 0.85, 0.1)
    };
    let e = root + d * l;
    let m = V3::splat(w + t + 0.3);
    let (lo, hi) = (root.min(e), root.max(e));
    Func(blade, lo.min(lo + n * bend) - m, hi.max(hi + n * bend) + m)
}

/// Fist round a pole of radius rp through c along axis; turn: +1 or -1, the way the fingers close.
pub fn grip(cfg: &Cfg, f: &mut Field, wr: V3, axis: V3, c: V3, rp: f64, turn: f64) {
    let ax = axis.unit();
    let u = (wr - c - ax * (wr - c).dot(ax)).unit();
    let vv = ax.cross(u) * turn;
    let r = cfg.pick(0.5, 0.58);
    f.add(limb(&[wr, wr * 0.4 + (c + u * (rp + 0.6)) * 0.6], &[0.95, 1.05], 6), 0.3);
    f.add(Ellipsoid(c + u * (rp + 0.6) + vv * 0.25, v(1.35, 0.8, 0.75), M3([ax, u.cross(ax), u])), 0.3);
    let mut arc = |z: f64, a0: f64, a1: f64, rr: f64, rad: [f64; 6]| {
        let p = linspace(a0.to_radians(), a1.to_radians(), 6);
        let p = p.map(|a| c + ax * z + (u * a.cos() + vv * a.sin()) * rr).collect::<Vec<_>>();
        f.add(limb(&p, &rad, 3), 0.05);
        for q in [1, 3] {
            f.add(Sphere(p[q], (rad[q] * 1.14).max(0.3)), 0.05); // knuckles
        }
    };
    for (i, end) in [255.0, 270.0, 262.0, 240.0].into_iter().enumerate() {
        let z = (1.5 - i as f64) * cfg.pick(0.86, 0.95);
        arc(z, 30.0, end, rp + r * 0.75, [1.0, 1.08, 1.0, 1.0, 0.94, 0.8].map(|q| r * q));
    }
    arc(1.5 * 0.86 + 0.75, -10.0, -165.0, rp + r * 0.8, [1.1, 1.15, 1.05, 1.0, 1.0, 0.85].map(|q| r * q));
}

/// Wide wet sleeve hanging from the line pts (shoulder side first) by drop[i] below it; open at the wrist end.
pub fn sleeve(cfg: &Cfg, pts: &[V3], drop: &[f64], seed: f64) -> impl Prim + 'static {
    let level = |p: &V3| v(p[0], p[1], 0.0);
    let along = arclen(&pts.iter().map(level).collect::<Vec<_>>());
    let along = along.iter().map(|l| l / along[along.len() - 1]).collect::<Vec<_>>();
    let curve = |y: Vec<f64>| Pchip::new(along.clone(), y);
    let xyz = [0, 1, 2].map(|i| curve(pts.iter().map(|p| p[i]).collect()));
    let fall = curve(drop.to_vec());
    let ss = linspace(0.0, 1.0, 700).collect::<Vec<_>>();
    let line = ss.iter().map(|&s| V3([0, 1, 2].map(|i| xyz[i].at(s)))).collect::<Vec<_>>();
    let falls = ss.iter().map(|&s| fall.at(s)).collect::<Vec<_>>();
    let flat = line.iter().map(level).collect::<Vec<_>>();
    let tangents = gradient(&flat).into_iter().map(V3::unit).collect::<Vec<_>>();
    let near = Cells::new(&flat, 0.25);
    let ripple = cfg.pick(0.13, 0.05);
    let fn_ = move |p: V3| {
        let i = near.nearest::<1>(v(p[0], p[1], 0.0))[0].0;
        let (q, t, s, dr) = (line[i], tangents[i], ss[i], falls[i]);
        let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
        let (side, end) = (-dx * t[1] + dy * t[0], (dx * t[0] + dy * t[1]).abs());
        let w = ((q[2] - p[2]) / dr).clamp(0.0, 1.2);
        let wave = 0.42 * w.clamp(0.0, 1.0) * (9.0 * s + 1.6 * w + seed).sin();
        let half = 0.62 + 0.42 * (PI * w.clamp(0.0, 1.0).powf(0.8)).sin() * (0.35 + 0.65 * s);
        let half = half + ripple * (26.0 * s + 3.0 * w + seed).cos() * (3.0 * w).clamp(0.0, 1.0);
        let low = q[2] - dr - 0.22 * (17.0 * s + seed).sin();
        let hz = (side - wave).abs() - half + 0.5;
        let d = hz.max(0.0).hypot(end) + hz.min(0.0) - 0.5;
        smax(smax(d * 0.75, p[2] - q[2], 0.5), low - p[2], 0.5)
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), &p| (a.min(p), b.max(p)));
    let deepest = drop.iter().copied().fold(0.0, f64::max);
    Func(fn_, v(lo[0] - 1.9, lo[1] - 1.9, lo[2] - deepest - 0.4), hi + V3::splat(1.9))
}

/// Bare head in the frame l (-y forward, the cranium about 1.6 mm in radius): hollow cheeks, wide eyes with a pupil, lips.
pub fn head_ops(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut ops = vec![
        add(l.ball(v(0.0, 0.3, 0.45), v(1.5, 1.8, 1.6)), 0.0),
        add(l.ball(v(0.0, -0.45, -0.55), v(1.2, 1.2, 1.5)), 0.4),
        add(l.sphere(v(0.0, -1.12, -1.78), 0.42), 0.5),
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(l.ball(v(s * 0.78, -1.1, -0.45), v(0.4, 0.38, 0.3)), 0.3)); // cheekbone
        ops.push(sub(l.ball(v(s * 0.88, -1.28, -1.15), v(0.3, 0.3, 0.42)), 0.4)); // sunken cheek
        ops.push(sub(l.ball(v(s * 0.56, -1.72, 0.05), v(0.44, 0.42, 0.33)), 0.14));
    }
    ops.push(add(l.cone(v(0.0, -1.5, 0.25), v(0.0, -1.86, -0.52), 0.17, 0.23), 0.14));
    ops.push(add(l.ball(v(0.0, -1.7, -0.62), v(0.34, 0.24, 0.15)), 0.1));
    for s in [-1.0, 1.0] {
        ops.push(add(l.sphere(v(s * 0.56, -1.22, 0.03), 0.34), 0.0));
        ops.push(add(l.ell(v(s * 0.57, -1.4, 0.3), v(0.42, 0.24, 0.15), rot(0.0, s * 8.0, 0.0)), 0.06)); // upper lid
        ops.push(add(l.ball(v(s * 0.57, -1.32, -0.27), v(0.36, 0.2, 0.14)), 0.1));
        ops.push(sub(l.sphere(v(s * 0.54, -1.66, 0.02), cfg.pick(0.15, 0.17)), 0.02)); // pupil
        // brow, raised at the inner end
        ops.push(add(l.ell(v(s * 0.6, -1.5, 0.6), v(0.46, 0.2, 0.16), rot(0.0, -s * 12.0, 0.0)), 0.12));
    }
    ops.push(add(l.ball(v(0.0, -1.5, -1.03), v(0.42, 0.2, 0.12)), 0.08));
    ops.push(add(l.ball(v(0.0, -1.46, -1.36), v(0.36, 0.22, 0.14)), 0.08));
    ops.push(sub(l.ball(v(0.0, -1.72, -1.19), v(0.34, 0.3, cfg.pick(0.075, 0.09))), 0.04));
    ops
}

/// Hair parted in the middle and combed down round that head, open over the face.
pub fn hair_cap(cfg: &Cfg, l: &Local) -> impl Prim + 'static {
    let (cfg, c, r) = (*cfg, l.c, l.r);
    let fn_ = move |p: V3| {
        let V3([x, y, z]) = r.inv(p - c);
        let q = v(x / 1.92, (y - 0.42) / 2.1, (z - 0.42) / 1.95);
        let side = q[0].abs();
        let d = (q.len() + 1e-6 - 1.0) * 1.95;
        let th = (q[1] + 0.15 * side).atan2(q[2] + 0.75); // strands leave the parting and run down and back
        let d = d - cfg.pick(0.10, 0.08) * (cfg.pick(24.0, 15.0) * th + 1.2 * side).sin() * (side * 4.0).clamp(0.0, 1.0);
        let d = d + cfg.pick(0.17, 0.2) * (-(x / 0.16).powi(2)).exp() * ((z - 0.4) * 2.0).clamp(0.0, 1.0);
        // the face: hair opens from the parting in two swags down to the cheeks
        let open = 1.62 - 0.82 * x.abs().powf(1.25);
        let face = smax(z - open, y + 0.62 + 0.25 * (-z).clamp(0.0, 2.0), 0.25);
        smax(d * 0.8, -face * 0.7, 0.2)
    };
    Func(fn_, c - V3::splat(2.6), c + V3::splat(2.6))
}
